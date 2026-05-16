use web_time::Instant;
use winit::{
    application::ApplicationHandler,
    event::*,
    event_loop::{ActiveEventLoop, EventLoopProxy},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

use crate::camera::*;
use crate::renderer::*;
use crate::robot::*;
use crate::world::*;

pub enum CustomEvent {
    Timer,
    RenderStateReady(Box<RenderState>),
}

pub struct App {
    pub state: Option<RenderState>,
    pub last_update: Instant,
    pub world: GameWorld,
    pub proxy: EventLoopProxy<CustomEvent>,
    pub total_time: f32,
    pub camera_controller: CameraController,
    pub last_mouse_pos: Option<(f32, f32)>,
}

impl App {
    pub fn new(proxy: EventLoopProxy<CustomEvent>) -> Self {
        Self {
            state: None,
            proxy,
            world: GameWorld::new(),
            camera_controller: CameraController {
                speed: 4.0,
                move_forward: false,
                move_backward: false,
                move_left: false,
                move_right: false,

                mouse_delta: (0.0, 0.0),
                is_looking: false,
            },
            last_update: Instant::now(),
            total_time: 0.0,

            last_mouse_pos: None,
        }
    }
}

impl ApplicationHandler<CustomEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() {
            let window_attributes = Window::default_attributes().with_title("wgpu Roboter Arena");
            let window = event_loop.create_window(window_attributes).unwrap();

            #[cfg(target_arch = "wasm32")]
            {
                use winit::platform::web::WindowExtWebSys;
                let web_window = web_sys::window().unwrap();
                let document = web_window.document().unwrap();
                let body = document.body().unwrap();
                let canvas = window.canvas().unwrap();
                body.append_child(&canvas).ok();

                let proxy = self.proxy.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let render_state = RenderState::new(window).await;

                    let _ = proxy.send_event(CustomEvent::RenderStateReady(Box::new(render_state)));
                });
            }

            #[cfg(not(target_arch = "wasm32"))]
            {
                let render_state = pollster::block_on(RenderState::new(window));
                self.state = Some(render_state);
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let state = match &mut self.state {
            Some(s) => s,
            None => return,
        };

        match event {
            WindowEvent::MouseInput {
                button,
                state: mouse_state,
                ..
            } if button == winit::event::MouseButton::Right => {
                self.camera_controller.is_looking =
                    mouse_state == winit::event::ElementState::Pressed;
            }

            WindowEvent::CursorMoved { position, .. } => {
                let x = position.x as f32;
                let y = position.y as f32;

                if self.camera_controller.is_looking
                    && let Some((last_x, last_y)) = self.last_mouse_pos
                {
                    self.camera_controller.mouse_delta.0 += x - last_x;
                    self.camera_controller.mouse_delta.1 += y - last_y;
                }
                self.last_mouse_pos = Some((x, y));
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key,
                        state: key_state,
                        repeat: false,
                        ..
                    },
                ..
            } => {
                let is_pressed = key_state == ElementState::Pressed;

                match physical_key {
                    PhysicalKey::Code(KeyCode::KeyW) | PhysicalKey::Code(KeyCode::ArrowUp) => {
                        self.camera_controller.move_forward = is_pressed;
                    }
                    PhysicalKey::Code(KeyCode::KeyS) | PhysicalKey::Code(KeyCode::ArrowDown) => {
                        self.camera_controller.move_backward = is_pressed;
                    }
                    PhysicalKey::Code(KeyCode::KeyA) | PhysicalKey::Code(KeyCode::ArrowLeft) => {
                        self.camera_controller.move_left = is_pressed;
                    }
                    PhysicalKey::Code(KeyCode::KeyD) | PhysicalKey::Code(KeyCode::ArrowRight) => {
                        self.camera_controller.move_right = is_pressed;
                    }

                    PhysicalKey::Code(KeyCode::Escape) if is_pressed => {
                        event_loop.exit();
                    }
                    PhysicalKey::Code(KeyCode::KeyC) if is_pressed => {
                        state.camera.mode = match state.camera.mode {
                            CameraMode::Orbit => {
                                println!("Kamera-Modus: FREE FLY");
                                CameraMode::Fly
                            }
                            CameraMode::Fly => {
                                println!("Kamera-Modus: ORBIT");

                                CameraMode::Orbit
                            }
                        };
                    }
                    _ => {}
                }
            }
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            WindowEvent::Resized(physical_size) => {
                state.resize(physical_size);
                state.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                let roboter_anzahl = self.world.roboter.len() as u32;
                match state.render(roboter_anzahl) {
                    Ok(_) => {}
                    Err(wgpu::CurrentSurfaceTexture::Lost)
                    | Err(wgpu::CurrentSurfaceTexture::Outdated) => {
                        state.resize(state.window.inner_size());
                    }
                    Err(wgpu::CurrentSurfaceTexture::Timeout)
                    | Err(wgpu::CurrentSurfaceTexture::Occluded) => {}
                    Err(e) => eprintln!("Kritischer Render-Status: {:?}", e),
                }
            }
            _ => (),
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(state) = &mut self.state {
            let now = Instant::now();
            let dt = now.duration_since(self.last_update).as_secs_f32();
            self.last_update = now;

            self.world.update(dt.min(0.1));

            let mut roboter_grafik_daten = Vec::new();
            for robot in &self.world.roboter {
                let color = if robot.id % 2 == 0 {
                    [0.0, 1.0, 1.0]
                } else {
                    [1.0, 0.5, 0.0]
                };
                roboter_grafik_daten.push(RobotInstance {
                    position: [robot.x, robot.y],
                    color,
                    rotation: robot.rotation,
                });
            }

            state.queue.write_buffer(
                &state.instance_buffer,
                0,
                bytemuck::cast_slice(&roboter_grafik_daten),
            );
            self.total_time += dt;
            state.camera.update_position(&self.camera_controller, dt);
            self.camera_controller.mouse_delta = (0.0, 0.0);

            state.camera_uniform.view_proj = state
                .camera
                .build_view_projection_matrix()
                .to_cols_array_2d();
            state.queue.write_buffer(
                &state.camera_buffer,
                0,
                bytemuck::cast_slice(&[state.camera_uniform]),
            );
            state.window.request_redraw();
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: CustomEvent) {
        match event {
            CustomEvent::Timer => {
                println!("Timer abgelaufen!");
            }
            CustomEvent::RenderStateReady(mut state) => {
                println!("WGPU ist bereit und ins Fenster eingehängt!");

                let current_size = state.window.inner_size();

                state.resize(current_size);

                self.state = Some(*state);

                self.last_update = Instant::now();

                if let Some(s) = &self.state {
                    s.window.request_redraw();
                }
            }
        }
    }
}
