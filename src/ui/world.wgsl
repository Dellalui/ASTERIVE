// Analytic ray intersections for the editor primitives. No world-sized mesh.
struct Camera {
    right: vec4f,
    up: vec4f,
    forward: vec4f,
    eye: vec4f,
    phase: vec4f,
    cells: vec4f,
}
@group(0) @binding(0) var<uniform> cam: Camera;

struct Vertex {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
}

@vertex fn vs(@builtin(vertex_index) i: u32) -> Vertex {
    let v = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    return Vertex(vec4f(v, 0.0, 1.0), v);
}

fn plane(v: vec3f, view: f32) -> vec3f {
    if view == 2.0 { return v.xyz; }
    if view == 3.0 { return v.zyx; }
    return v.xzy;
}

fn lines(p: vec2f, pixel: vec2f) -> f32 {
    let d = abs(fract(p + 0.5) - 0.5) / pixel;
    let coverage = clamp(1.0 - d, vec2f(0.0), vec2f(1.0))
        * (1.0 - smoothstep(vec2f(0.16), vec2f(0.48), pixel));
    return max(coverage.x, coverage.y);
}

@fragment fn fs(v: Vertex) -> @location(0) vec4f {
    let view = cam.forward.w;
    let ortho = view != 0.0;
    let shift = (cam.right.xyz * v.uv.x * cam.right.w + cam.up.xyz * v.uv.y) * 0.57735027;
    let off = select(vec3f(0.0), shift * cam.up.w, ortho);
    let ray = normalize(cam.forward.xyz + select(shift, vec3f(0.0), ortho));
    let eye = cam.eye.xyz + off;
    let unit = cam.eye.w;
    let dir = plane(ray, view);
    let base = plane(cam.cells.xyz, view);
    let start = plane(off / unit, view);
    let denom = select(dir.z, 0.000001, abs(dir.z) < 0.000001);
    let t = -(base.z + start.z) / denom;
    let local = start.xy + dir.xy * t;
    let coord = plane(cam.phase.xyz, view).xy + local;
    let pixel = max(fwidth(local), vec2f(0.000001));
    let minor = lines(coord, pixel);
    let major = lines(coord * 0.1, pixel * 0.1);
    let fade = 1.0 - smoothstep(25.0, 100.0, abs(t));
    var color = vec3f(0.018, 0.022, 0.030);
    if cam.phase.w > 0.0 && t > 0.0 && abs(dir.z) > 0.000001 {
        color += vec3f(0.76, 0.85, 1.0) * max(0.24 * minor, 0.45 * major) * fade;
        let axis = abs(base.xy + local) / pixel;
        let red = vec3f(0.96, 0.29, 0.25);
        let green = vec3f(0.32, 0.85, 0.48);
        let blue = vec3f(0.22, 0.56, 1.0);
        color = mix(color, select(red, blue, view == 3.0), fade * clamp(1.5 - axis.y, 0.0, 1.0));
        color = mix(color, select(blue, green, view >= 2.0), fade * clamp(1.5 - axis.x, 0.0, 1.0));
    }

    // Unit cube centered on the origin. Grid is a reference overlay behind solids.
    let safe = select(ray, vec3f(1e-8), abs(ray) < vec3f(1e-8));
    let a = (vec3f(-0.5) - eye) / safe;
    let b = (vec3f(0.5) - eye) / safe;
    let lo = min(a, b);
    let hi = max(a, b);
    let entry = max(lo.x, max(lo.y, lo.z));
    let exit_t = min(hi.x, min(hi.y, hi.z));
    if exit_t >= max(entry, 0.00001) {
        let hit = abs(eye + ray * select(entry, exit_t, entry < 0.00001));
        let side = max(hit.x, max(hit.y, hit.z));
        let light = select(select(0.56, 0.76, hit.z == side), 1.0, hit.y == side);
        color = vec3f(0.82, 0.87, 0.94) * light;
    }
    return vec4f(color, 1.0);
}
