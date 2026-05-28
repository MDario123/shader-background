//! This example is horrible. Please make a better one soon.

use std::{path::PathBuf, time::Instant};

use anyhow::Result;
use mlua::ObjectLike;
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState},
    delegate_compositor, delegate_layer, delegate_output, delegate_pointer, delegate_registry,
    delegate_seat,
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        Capability, SeatHandler, SeatState,
        pointer::{PointerEvent, PointerEventKind, PointerHandler},
    },
    shell::{
        WaylandSurface,
        wlr_layer::{
            Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
            LayerSurfaceConfigure,
        },
    },
};
use wayland_client::{
    Connection, Proxy, QueueHandle,
    globals::registry_queue_init,
    protocol::{wl_output, wl_pointer, wl_seat, wl_surface},
};

use crate::render::{
    BindGroupParams, RenderParams, Renderer, RendererConfig, WaylandSurfaceHandle,
};

struct SimpleLayer {
    lua: mlua::Lua,
    registry_state: RegistryState,
    seat_state: SeatState,
    output_state: OutputState,

    exit: bool,
    first_configure: bool,
    width: u32,
    height: u32,
    layer: Option<LayerSurface>,
    pointer: Option<wl_pointer::WlPointer>,
    prev_frame_time: Instant,

    renderer_state: Option<Renderer>,
}

pub struct AppConfig {
    pub path: PathBuf,
}

pub fn run(config: AppConfig) -> Result<()> {
    let lua = mlua::Lua::new();
    lua.load(config.path.join("main.lua")).exec().unwrap();

    // All Wayland apps start by connecting the compositor (server).
    let conn = Connection::connect_to_env().unwrap();

    // Enumerate the list of globals to get the protocols the server implements.
    let (globals, mut event_queue) = registry_queue_init(&conn).unwrap();
    let qh = event_queue.handle();

    let mut simple_layer = SimpleLayer {
        lua,
        registry_state: RegistryState::new(&globals),
        seat_state: SeatState::new(&globals, &qh),
        output_state: OutputState::new(&globals, &qh),

        exit: false,
        first_configure: true,
        width: 0,
        height: 0,
        layer: None,
        pointer: None,
        prev_frame_time: Instant::now(),

        renderer_state: None,
    };

    // We don't draw immediately, the configure will notify us when to first draw.
    loop {
        event_queue.blocking_dispatch(&mut simple_layer).unwrap();

        if simple_layer.exit {
            break;
        }
    }

    Ok(())
}

impl CompositorHandler for SimpleLayer {
    fn scale_factor_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _new_factor: i32,
    ) {
        // Not needed for this example.
    }

    fn transform_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _new_transform: wl_output::Transform,
    ) {
        // Not needed for this example.
    }

    fn frame(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _time: u32,
    ) {
        self.lua
            .globals()
            .get_path::<mlua::Function>("Config?.events?.frame")
            .unwrap()
            .call::<()>((self.prev_frame_time.elapsed().as_secs_f64(),))
            .unwrap();

        self.prev_frame_time = Instant::now();

        self.draw(qh);
    }

    fn surface_enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
        // Not needed for this example.
    }

    fn surface_leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
        // Not needed for this example.
    }
}

impl OutputHandler for SimpleLayer {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }

    fn new_output(
        &mut self,
        conn: &Connection,
        qh: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        if self.layer.is_some() {
            return;
        }

        let desired_output: String = self
            .lua
            .globals()
            .get::<mlua::Table>("Config")
            .unwrap()
            .get("monitor")
            .unwrap();

        let output_state = &self.output_state;

        let info = output_state.info(&output);

        if info.and_then(|i| i.name).unwrap_or("".to_string()) == desired_output {
            let (globals, _) = registry_queue_init::<Self>(conn).unwrap();
            let compositor =
                CompositorState::bind(&globals, qh).expect("wl_compositor is not available");
            let layer_shell = LayerShell::bind(&globals, qh).expect("layer shell is not available");

            let surface = compositor.create_surface(qh);
            let layer = layer_shell.create_layer_surface(
                qh,
                surface,
                Layer::Background,
                Some("background"),
                Some(&output),
            );

            layer.set_anchor(Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT);
            layer.set_exclusive_zone(-1); // -1 = don't reserve any space
            layer.set_keyboard_interactivity(KeyboardInteractivity::None);
            layer.set_size(0, 0); // 0,0 = fill anchored region
            layer.commit();

            self.layer = Some(layer);
        }
    }

    fn update_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
    }

    fn output_destroyed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
    }
}

impl LayerShellHandler for SimpleLayer {
    fn closed(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _layer: &LayerSurface) {
        self.exit = true;
    }

    fn configure(
        &mut self,
        conn: &Connection,
        qh: &QueueHandle<Self>,
        layer: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _serial: u32,
    ) {
        println!("AAAAAAAAAAAAAAAA");
        if configure.new_size.0 == 0 || configure.new_size.1 == 0 {
            panic!("Invalid dimensions");
        } else {
            self.width = configure.new_size.0;
            self.height = configure.new_size.1;
        }

        let raw_display = conn.backend().display_ptr() as *mut _;
        let raw_surface = layer.wl_surface().id().as_ptr() as *mut _;
        let handle = WaylandSurfaceHandle {
            display: raw_display,
            surface: raw_surface,
        };

        let bind_groups: Vec<usize> = self.lua.globals().get_path("Config.bind_groups").unwrap();

        let mut renderer_state = pollster::block_on(Renderer::new(
            handle,
            self.width,
            self.height,
            RendererConfig {
                bind_groups,
                shader_path: self.lua.globals().get_path("Config.shader_path").unwrap(),
            },
        ))
        .expect("Renderer");
        renderer_state
            .surface
            .configure(&renderer_state.device, &renderer_state.surface_config);
        renderer_state.is_surface_configured = true;
        self.renderer_state = Some(renderer_state);

        // Initiate the first draw.
        if self.first_configure {
            self.first_configure = false;
            self.draw(qh);
        }
    }
}

impl SeatHandler for SimpleLayer {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }

    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}

    fn new_capability(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer && self.pointer.is_none() {
            println!("Set pointer capability");
            let pointer = self
                .seat_state
                .get_pointer(qh, &seat)
                .expect("Failed to create pointer");
            self.pointer = Some(pointer);
        }
    }

    fn remove_capability(
        &mut self,
        _conn: &Connection,
        _: &QueueHandle<Self>,
        _: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer && self.pointer.is_some() {
            println!("Unset pointer capability");
            self.pointer.take().unwrap().release();
        }
    }

    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl PointerHandler for SimpleLayer {
    fn pointer_frame(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _pointer: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        use PointerEventKind::*;
        for event in events {
            // Ignore events for other surfaces
            if self
                .layer
                .as_ref()
                .is_some_and(|l| l.wl_surface() != &event.surface)
            {
                continue;
            }

            let lua_handlers: mlua::Table = self
                .lua
                .globals()
                .get_path("Config?.events?.pointer")
                .unwrap_or(self.lua.create_table().unwrap());

            match event.kind {
                Enter { .. } => {
                    if let Ok(f) = lua_handlers.get::<mlua::Function>("enter") {
                        f.call::<()>(()).unwrap();
                    }
                }
                Leave { .. } => {
                    if let Ok(f) = lua_handlers.get::<mlua::Function>("leave") {
                        f.call::<()>(()).unwrap();
                    }
                }
                Motion { .. } => {
                    if let Ok(f) = lua_handlers.get::<mlua::Function>("motion") {
                        f.call::<()>((event.position.0, event.position.1)).unwrap();
                    }
                }
                Press { button, .. } => {
                    if let Ok(f) = lua_handlers.get::<mlua::Function>("press") {
                        f.call::<()>((event.position.0, event.position.1, button))
                            .unwrap();
                    }
                }
                Release { button, .. } => {
                    if let Ok(f) = lua_handlers.get::<mlua::Function>("release") {
                        f.call::<()>((button,)).unwrap();
                    }
                }
                Axis { .. } => {
                    if let Ok(f) = lua_handlers.get::<mlua::Function>("axis") {
                        f.call::<()>(()).unwrap();
                    }
                }
            }
        }
    }
}

impl SimpleLayer {
    pub fn draw(&mut self, qh: &QueueHandle<Self>) {
        let width = self.width;
        let height = self.height;

        let layer = match self.layer.as_mut() {
            Some(x) => x,
            None => {
                return;
            }
        };

        let renderer_state = match self.renderer_state.as_mut() {
            Some(x) => x,
            None => {
                return;
            }
        };

        // We can't render unless the surface is configured
        if !renderer_state.is_surface_configured {
            return;
        }

        // Damage the entire window
        layer
            .wl_surface()
            .damage_buffer(0, 0, width as i32, height as i32);

        // Request our next frame
        layer.wl_surface().frame(qh, layer.wl_surface().clone());

        let mut bind_group_params = Vec::with_capacity(renderer_state.config.bind_groups.len());
        for (i, &p) in renderer_state.config.bind_groups.iter().enumerate() {
            let mut params = Vec::with_capacity(p);

            let data = self.lua.globals().get::<mlua::Table>("Data").unwrap();
            let bind_group_data = data.get::<mlua::Table>(i + 1).unwrap();
            for i in 0..p {
                params.push(bind_group_data.get::<f32>(i + 1).unwrap());
            }

            bind_group_params.push(BindGroupParams { params });
        }
        renderer_state.render(RenderParams {
            vertices: 0..3,
            instances: 0..1,
            bind_group_params,
        });
    }
}

delegate_compositor!(SimpleLayer);
delegate_output!(SimpleLayer);

delegate_seat!(SimpleLayer);
delegate_pointer!(SimpleLayer);

delegate_layer!(SimpleLayer);

delegate_registry!(SimpleLayer);

impl ProvidesRegistryState for SimpleLayer {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState, SeatState];
}
