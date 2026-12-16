//! Right-handed world in metres, Y up. Only camera-relative values reach the GPU.
use std::f64::consts::FRAC_PI_2;

pub type V = [f64; 3];

pub fn offset(a: V, b: V, k: f64) -> V {
    std::array::from_fn(|i| a[i] + b[i] * k)
}

#[derive(Clone, Copy)]
pub struct Camera {
    pub pivot: V,
    pub distance: f64,
    yaw: f64,
    pitch: f64,
    pub view: usize,
}

impl Camera {
    pub fn new(view: usize) -> Self {
        let (yaw, pitch) = match view {
            0 => (0.65, 0.48),
            1 => (0.0, FRAC_PI_2),
            2 => (0.0, 0.0),
            _ => (FRAC_PI_2, 0.0),
        };
        Self {
            pivot: [0.0; 3],
            distance: 6.0,
            yaw,
            pitch,
            view,
        }
    }

    pub fn basis(self) -> [V; 3] {
        let (s, c) = self.yaw.sin_cos();
        let (p, q) = self.pitch.sin_cos();
        [[c, 0.0, -s], [-s * p, q, -c * p], [-s * q, -p, -c * q]]
    }

    pub fn eye(self) -> V {
        offset(self.pivot, self.basis()[2], -self.distance)
    }

    pub fn rotate(&mut self, dx: f64, dy: f64, fly: bool) {
        if self.view != 0 {
            return;
        }
        let eye = self.eye();
        self.yaw = (self.yaw - dx * 0.005).rem_euclid(std::f64::consts::TAU);
        let limit = FRAC_PI_2 - 0.001;
        self.pitch = (self.pitch + dy * if fly { 0.005 } else { -0.005 }).clamp(-limit, limit);
        if fly {
            self.pivot = offset(eye, self.basis()[2], self.distance);
        }
    }

    pub fn translate(&mut self, x: f64, y: f64, z: f64) {
        let [right, up, forward] = self.basis();
        self.pivot = offset(offset(offset(self.pivot, right, x), up, y), forward, z);
    }

    pub fn zoom(&mut self, amount: f64) {
        let next = (self.distance * (-amount * 0.003).exp()).clamp(0.01, 1.0e12);
        if next.is_finite() {
            self.distance = next;
        }
    }

    pub fn step(self) -> f64 {
        10.0_f64.powf((self.distance / 6.0).log10().round())
    }

    pub fn uniforms(self, aspect: f32, grid: bool) -> [[f32; 4]; 6] {
        let [r, u, f] = self.basis();
        let eye = self.eye();
        let step = self.step();
        let row = |v: V, w: f32| [v[0] as f32, v[1] as f32, v[2] as f32, w];
        let phase = eye.map(|v| v.rem_euclid(10.0 * step) / step);
        [
            row(r, aspect),
            row(u, self.distance as f32),
            row(f, self.view as f32),
            row(eye, step as f32),
            row(phase, if grid { 1.0 } else { 0.0 }),
            row(eye.map(|v| v / step), 0.0),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbit_and_fly_keep_distinct_anchors() {
        let mut c = Camera::new(0);
        c.rotate(120.0, 80.0, false);
        assert_eq!(c.pivot, [0.0; 3]);
        let eye = c.eye();
        c.rotate(-120.0, 1200.0, true);
        for (a, b) in c.eye().into_iter().zip(eye) {
            assert!((a - b).abs() < 1e-10);
        }
    }

    #[test]
    fn distant_grid_preserves_submetre_phase() {
        let mut c = Camera::new(2);
        c.pivot[0] = 1e12;
        c.translate(0.125, 0.0, 0.0);
        assert_eq!(c.uniforms(1.0, true)[4][0], 0.125);
        assert_eq!(c.step(), 1.0);
        c.zoom(-800.0);
        assert_eq!(c.step(), 10.0);
        c.zoom(800.0);
        assert_eq!(c.step(), 1.0);
    }

    #[test]
    fn repeated_navigation_stays_finite() {
        for view in 0..4 {
            let mut c = Camera::new(view);
            for i in 0..10000 {
                c.zoom(if i % 200 < 100 { 150.0 } else { -150.0 });
                c.rotate(2.0, -1.0, i % 2 == 0);
                c.translate(0.1, -0.2, 0.3);
                assert!(
                    c.uniforms(1.6, true)
                        .iter()
                        .flatten()
                        .all(|v| v.is_finite())
                );
            }
        }
    }
}
