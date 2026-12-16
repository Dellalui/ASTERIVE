use eframe::egui_wgpu::{self, CallbackResources, ScreenDescriptor};
use wgpu::*;

pub struct Frame(pub [[f32; 4]; 6]);

struct Resources {
    pipeline: RenderPipeline,
    buffer: Buffer,
    group: BindGroup,
}

pub fn install(state: &egui_wgpu::RenderState) {
    let device = &state.device;
    let shader = device.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: ShaderSource::Wgsl(include_str!("world.wgsl").into()),
    });
    let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("Asterive scene"),
        layout: None,
        vertex: VertexState {
            module: &shader,
            entry_point: Some("vs"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(FragmentState {
            module: &shader,
            entry_point: Some("fs"),
            targets: &[Some(state.target_format.into())],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview: None,
        cache: None,
    });
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("Camera"),
        size: 96,
        usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let group = device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    });
    state.renderer.write().callback_resources.insert(Resources {
        pipeline,
        buffer,
        group,
    });
}

impl egui_wgpu::CallbackTrait for Frame {
    fn prepare(
        &self,
        _device: &Device,
        queue: &Queue,
        _screen: &ScreenDescriptor,
        _encoder: &mut CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<CommandBuffer> {
        if let Some(scene) = resources.get::<Resources>() {
            let mut bytes = [0; 96];
            let (words, _) = bytes.as_chunks_mut::<4>();
            for (dst, value) in words.iter_mut().zip(self.0.iter().flatten()) {
                dst.copy_from_slice(&value.to_le_bytes());
            }
            queue.write_buffer(&scene.buffer, 0, &bytes);
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: eframe::egui::PaintCallbackInfo,
        pass: &mut RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        if let Some(scene) = resources.get::<Resources>() {
            pass.set_pipeline(&scene.pipeline);
            pass.set_bind_group(0, &scene.group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}
