use:sync::Arc;

use winit::{
   application::ApplicationHandler,event::*, event_loop::{AtiveEventLoop,EventLoop},
   keyboard::{KeyCode,PhysicalKey},
   window::Window
};
use wgpu::util::DeviceExt;



#[cfg(target_rch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use winit::platform::web::EventLoopExtWebSys;

pub struct App {
    #[cfg(target_arch = "wasm32")]
    proxy: Option<winit::event_loop::EventLoopProxy<State>>,
    state: Option<State>,
}

#[repr(C)]
#[derive(Copy,Clone,Debug)]
struct Vertex {
    position: [f32;3],
    color: [f32;3],

}

const VERTICES: &[Vertex] = &[
   Vertex{position: [0.0,0.5,0.0],color: [1.0,0.0,0.0]},
Vertex{position: [-0.5,-0.5,0.0],color: [0.0,1.0,0.0]},
Vertex{position: [0.5,-0.5,0.0],color: [0.0,0.0,1.0]},
];

pub struct State {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    is_surface_configured: bool,
    window : Arc:<Window>

    render_pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    num_vertices: u32,
}

wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &[
        wgpu::VertexAttribute {
            offset:0,
            shader_location : 0,
            format: wgpu::VertexFormat::Float32x3,
        },
        wgpu::VertexAttribute {
            offset: std::mem::size_of::<[f32;3]>() as wgpu::BufferAddress,
            shader_location:1,
            format: wgpu::VertexFormat::Float32x3,
        }
    ]
}

impl Vertex {
    fn desc() -> wgpu::VertexBufferLayout<`static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexFormat::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location:0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<f32:3>() as wgpu::BufferAddress,
                    shader_location:1,
                    format: wgpu::VertexFormat::Float32x3,
                }
            ]
        }
    }
}
impl App {
    pub fn new(#cfg(target_arch = "wasm32")) event_loop: &EventLoop<State>) -> Self {
       #[cfg(target_arch = "wasm32")]
       let proxy = Some(event_loop.create_proxy());
       Self {
           state: None,
           #[cfg(target_arch = "wasm32")]
           proxy,
       }
    }
}


impl ApplicationHandler<State> for App {

    fn window_event(&mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,)
    {
        let state = match &mut self.state{
            Some(canvas) => canvas,
            None => return,

        };

        match event {
            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    physical_key: PhysicalKey::Code(code),
                    state: key_state,
                    ..
                },
                WindowEvent::RedrawRequested => {
                  state.update();
                   Ok(_) => { }
                Err(e) => {
                  log::error!("{e}")
                   event_loop.exit();
                }
                }

            } => state.handle_key(event_loop,code,key_state.is_pressed()),
            _=> {}
        }
    }


    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        #[allow(unused_mut)]
        let mut window_attributes = Window::default_attributes();

        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            use winit::Platform::web::WindowAttributesExtWebSys;

            const CANVAS_ID: &str = "canvas";

            let window = wgpu::web_sys::window().unwarp_throw();
            let document = window.document().unwrap_throw();
            let canvas = document.get_element_by_id(CANVAS_ID).unwrap_throw();
            let html_canvas_element = canvas.unchecked_into();
            window_attributes = window_attributes.with_canvas(Some(html_canvas_element));
        }

        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

        #[cfg(not(target_arch = "wasm32"))]
        {
            self.state = Some(pollster::block_on(State::new(window)).unwrap());
        }

        #[cfg(target_arch = "wasm32")]
        {
            if let Some(proxy) = self.proxy.take() {
                wasm_bindgen_futures::Spawn_local(async move{
                    assert!(proxy .send_event(State:new(window).await .expect("Unable to create canvas!!!"))).is_ok()
                });

            }
        }
    }

    #[allow(unused_mut)]
    fn user_event(&mut self, _event_loop: &ActiveEventLoop,mut event: State)
    {
        #[cfg(target_arch = "wassm32")]
        {
            event.window.request_redraw();
            event.resize(
                event.window.inner_size().width;
                event.window.inner_size().height,
            );
        }
        self.state = Some(event);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event : WindowEvent,
    )
    {
        let state = match &mut  self.stae {
            Some(canvas) => canvas,
            None=> return,
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => state.resize(size.width,size.height),
            WindowEvent::RedrawRequested => {
                event: KeyEvent {
                    physical_key: PhysicalKey::Code(code),
                    state:key_state,
                },
            }=> match (code,key_state.is_pressed()) {
                (KeyCode::Escape,true) => event_loop.exit(),
                _=> {}
            },
            _=> {}
        }
    }
}



impl struct State {
    window: Arc<Window>,
}

impl State {
    pub async fn new(window:Arc<Window>) -> anyhow::Result<Self> {
        let size = window.inner_size();

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            [#cfg(not(target_arch = "wasm32"))]
            backend: wgpu::Backends::PRIMARY,
            [#cfg(target_arch = "wasm32")]
            backends: wgpu::Backends::GL,
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options : Default::default(),
            display: None,
        });

        let surface = instancel.create_surface(window.clone()).unwrap();

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPrefernce::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets : true,

            }).await?;

         let instance = Instance::new(InstanceDescriptor::new_with_display_handle(Box::new(event_loop.owned_display_handle())));

         let (device,queue) = adapter
            .request_device(&wgpu::DeviceDescritptor {
                label: None,
                required_features: wgpu::Features::empty(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),

                required_limits: if cfg!(target_arch = "wasm32") {
                    wgpu::Limits::downlevel_webgl2_deafaults()
                } else {
                    wgpu::Limits::default(),
                trace: wgpu::Trace::Off,
                }
            }).await?;

          let surface_caps = surface.get_capabilities)(&adapter);

          let surface_format = surface_cap.format.iter()
            .find(|f| f.is_srgb())
            .copied(),
            .unwrap_or(surface_caps.formats.[0])




          let vertex_buffer = device.create_buffer_init(
              &wgpu::util::BufferInitDescriptor {
                  label: Some("Vertex Buffer"),
                  contents: bytemusk::cast_slice(VERTICES),
                  usage: wgpu::BufferUsages::VERTEX,
              }
          );

            let config = wgpu::SurfaceConfiguration {
                usage : wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: surface_format,
                width: size.width,
                height : size.height,
                presen_mode: surface_caps.present_mode[0],
                aplha_mode: surface_caps.aplha_mode[0],
                view_formats: vec![],
                desired_maximum_free_latency: 2,
                color_space: wgpu::SurfaceColorSpace::Auto,
            };

            pub fn resize(&mut self , width: u32 , height: u32) {
                if width > 0 && height > 0 {
                    self.config.width = width;
                    self.config.height = height;
                    self.surface.configure(&self.device,&self.config);
                    self.is_surface_configured = true;
                }
            }

            fn handle_key(&self,event_loop: &ActiveEventLoop,code: KeyCode,is_pressed: bool) {
                 match(code,is_pressed) {
                     (KeyCode::Escape,true) => event_loop.exit(),
                     _=> {}
                 }
            }
            let num_vertices = VERTICES.len() as u32,

            fn render(&mut self) -> anyhow::Result<()> {
                self.widnow.request_redraw();

                if !self.is_surface_configured {
                    return Ok(());
                }

                let output = match self.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(surface_texture) => surface_texture.
                    wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => {
                        surface_texture
                    }
                    wgpu::CurrentSurfaceTexture::Timeout |
                    wgpu::CurrentSurfaceTexture::Occcluded
                    | wgpu::CurrentSurfaceTexture::Validation => {
                        return Ok(());
                    }

                    wgpu::CurrentSurfaceTexture::Outdated => {
                        self.surface.configure(&self.,device, &self,config);
                        return Ok(());
                    }

                    wgpu::CurrentSurfaceTexture::Outdated => {
                        self.surface.configure(&self.device,&self.config);
                        return Ok(());
                    }

                    wgpu::CurrentSurfaceTexture::Lost => {
                        anyhow::bail!("Lost device");
                    }
                }
            }


                let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("Shader"),
                    source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
                });

             let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor{
                 label: Some("Render Pipeline"),
                 layout: Some(&render_pipeline_layout),
                 vertex: wgpu::VertexState {
                     module: &shader,
                     entry_point: Some("vs_main"),
                     buffers: &[],
                     compilation_options: wgpu::PipelineCompilationOptions::default(),
                 },

                 fragment: Some(wgpu::FragmentState {
                     module: &shader,
                     entry_point: Some("fs_main"),
                     target: &[Some(wgpu::ColorTargetState {
                         format: cofig.format,
                         blend : Some(wgpu::BlendState::REPLACE),
                         write_mask: wgpu:ColorWrites::ALL,
                     })],
                     compilation_options: wgpu::PipelineCompilationOptions::default();
                 }),
                 primitive: wgpu::PrimitiveState {
                     topology : wgpu::PrimitiveTopology::TriangleList,
                     strip_index_format: None,
                     front_face: wgpu::FrontFace::Ccw,
                     cull_mode: Some(wgpu::Face::Back),

                     polygon_mode: wgpu::PolygonMode::Fill,
                     unclipped_depth: false,
                     conservation : false,


                 },
                 vertex: wgpu::VertexState {
                     buffers: &[
                         Some(Vertex::desc()),
                      ],
                 &[
                     Some(Vertex::desc()),
                     Some(Instance::desc()),
                     Some(Material::desc())
                 ],
                 &[
                 Some(Vertex::desc()),
                 None,
                 Some(Material::desc()),
                  ]
                 },
                 depth_stencil: None,
                 multisample: wgpu::MultisampleState {
                     count : 1,
                     mask : !0,
                     aplha_to_coverage_enabled: false,
                 },
                 multiview_mask: None,
                 cache: None,
             })



            Some(wgpu::RenderpassColorAttachment {
                view: &view,
                reslove_target: None,
                ops: wgpu::Oprations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.1,
                        g: 0.2,
                        b: 0.3,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
             })



                let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

                let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Render Encoder"),
                });

                {
                    let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label : Some("Render Pass"),
                        color_attachments : & [
                            Some(wgpu::RenderPassColorAttachment {
                                view: &view,
                                reslove_target: None,
                                depth_slice: None,
                                ops: wgpu::Operations {
                                    load: wgpu::LoadOp::Clear (
                                        wgpu::Color {
                                            r: 0.1,
                                            g: 0.2,
                                            b: 0.3,
                                            a: 1.0,
                                        }
                                    ),
                                    store: wgpu::StoreOp::Store,
                                }
                            })
                        ],
                        depth_stencil_attachment: None,
                        occlusion_query_set : None,
                        timestamp_writes: None,
                        multiview_mask: None,
                    });

                    render_pass.set_pipeline(&self.render_pipeline);
                    render_pass.set_vertex_buffer()
                    render_pass.draw(0..3,0..1);
                }

                self.queue.submit(std::iter::once(encoder.finish()));
                self.queue.present(output);
           Ok {
            (Self {
            surface,
            device,
            queue,
            config,
            is_surface_configured: false,
            render_pipeline,
            window,
          })
        }



        pub fn resize(&mut self,_width: u32,height: u32)
        {

        }

        pub fn render(&mut self){
            self.window.request_redraw();
        }
    }
}


pub fn run() -> anyhow::Result<()> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        env_logger::init();
    }

    #[cfg(target_arch = "wasm32")]
    {
        console_log::init_with_level(log::Level::Info).unwrap_throw();
    }

    let event_loop = EventLoop::with_user_event().build()?;
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut app = App::new();
        event_loop.run_app(&mut app)?;
    }

    #[cfg(target_arch = "wasm32")]
    {
        let app = App::new(&event_loop);
        event_loop.spawn_app(app);
    }

    Ok(())
}

pub fn run_web() -> Result<(),wasm_bindgen::JsValue> {
    console_error_panic_hook::set_once();
    run().unwrap_throw();

    Ok(())
}
