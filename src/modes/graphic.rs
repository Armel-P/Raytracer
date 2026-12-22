use crate::parsing::parse_file::parse_file;
use crate::scene::{Scene, Axis};
use crate::ppm::write_file;

use std::path::Path;
use std::sync::Arc;
use std::num::NonZeroU32;
use std::fs::create_dir_all;

use winit::{
    application::ApplicationHandler,
    event::{WindowEvent, ElementState},
    event_loop::{ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowAttributes},
};
use softbuffer::{Context, Surface};

pub fn graphic_mode(yaml_path: String) -> i32 {
    let scene = match parse_file(&yaml_path) {
        Ok(s) => s,
        Err(_) => return 84,
    };

    let output_folder = match Path::new(&yaml_path).file_stem() {
        Some(stem) => format!("{}_screenshots/", stem.to_string_lossy()),
        None => "screenshots/".to_string(),
    };

    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = RaytracerApp::new_pending(scene, output_folder);
    event_loop.run_app(&mut app).unwrap();

    0
}

pub struct RaytracerApp {
    scene: Scene,
    output_folder: String,
    screenshots_count: i16,
    to_render: bool,
    shift_pressed: bool,

    camera_select: bool,
    currently_select: usize,

    window: Option<Arc<Window>>,
    surface: Option<Surface<Arc<Window>, Arc<Window>>>,
}

impl RaytracerApp {
    pub fn new_pending(scene: Scene, output_folder: String) -> Self {
        Self {
            scene,
            output_folder,
            screenshots_count: 0,
            to_render: true,
            shift_pressed: false,
            camera_select: true,
            currently_select: 0,
            window: None,
            surface: None,
        }
    }
}

impl RaytracerApp {
    fn redraw(&mut self) {
        self.to_render = true;
        self.window.as_ref().unwrap().request_redraw();
    }
}

impl ApplicationHandler for RaytracerApp {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let (w, h) = self.scene.screen_size;
        
        let attrs = WindowAttributes::default()
            .with_title("Raytracer")
            .with_inner_size(winit::dpi::PhysicalSize::new(w, h))
            .with_resizable(false);

        let window = Arc::new(event_loop.create_window(attrs).unwrap());
        let context = Context::new(Arc::clone(&window)).unwrap();
        let mut surface = Surface::new(&context, Arc::clone(&window)).unwrap();

        surface.resize(
            NonZeroU32::new(w).unwrap(),
            NonZeroU32::new(h).unwrap(),
        ).unwrap();

        self.window = Some(window);
        self.surface = Some(surface);

        let directory = Path::new(&self.output_folder);
        if !directory.exists() {
            let _ = create_dir_all(directory);
        }
    }

    fn window_event(&mut self, event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),

            WindowEvent::KeyboardInput { event, .. } => {
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Escape) => {
                        if event.state == ElementState::Pressed {
                            event_loop.exit();
                        }
                    }

                    PhysicalKey::Code(KeyCode::KeyC) => {
                        if event.state == ElementState::Pressed {
                            if !self.camera_select {
                                self.camera_select = true;
                                println!("Camera mode selected")
                            }
                        }
                    }

                    PhysicalKey::Code(KeyCode::KeyO) => {
                        if event.state == ElementState::Pressed {
                            if self.camera_select {
                                self.camera_select = false;
                                self.currently_select = 0;
                                println!("Object mode selected")
                            } else {
                                self.currently_select += 1;

                                if self.currently_select == self.scene.objects.len() {
                                    self.currently_select = 0;
                                }
                            }
                            println!("Current selected object: {}", self.scene.objects[self.currently_select].get_name());
                        }
                    }

                    PhysicalKey::Code(KeyCode::ShiftLeft) | PhysicalKey::Code(KeyCode::ShiftRight) => {
                        self.shift_pressed = event.state == ElementState::Pressed;
                    }

                    PhysicalKey::Code(KeyCode::KeyX) => {
                        if event.state == ElementState::Pressed {
                            if self.camera_select {
                                self.scene.camera.move_cam(Axis::X, !self.shift_pressed);
                            } else {
                                self.scene.objects[self.currently_select].move_obj(Axis::X, !self.shift_pressed)
                            }
                            self.redraw();
                        }
                    }

                    PhysicalKey::Code(KeyCode::KeyY) => {
                        if event.state == ElementState::Pressed {
                            if self.camera_select {
                                self.scene.camera.move_cam(Axis::Y, !self.shift_pressed);
                            } else {
                                self.scene.objects[self.currently_select].move_obj(Axis::Y, !self.shift_pressed)
                            }
                            self.redraw();
                        }
                    }

                    PhysicalKey::Code(KeyCode::KeyZ) => {
                        if event.state == ElementState::Pressed {
                            if self.camera_select {
                                self.scene.camera.move_cam(Axis::Z, !self.shift_pressed);
                            } else {
                                self.scene.objects[self.currently_select].move_obj(Axis::Z, !self.shift_pressed)
                            }
                            self.redraw();
                        }
                    }

                    PhysicalKey::Code(KeyCode::KeyU) => {
                        if event.state == ElementState::Pressed {
                            if !self.camera_select {
                                self.scene.objects[self.currently_select].scale_obj(true);
                                self.redraw();
                            }
                        }
                    }

                    PhysicalKey::Code(KeyCode::KeyD) => {
                        if event.state == ElementState::Pressed {
                            if !self.camera_select {
                                self.scene.objects[self.currently_select].scale_obj(false);
                                self.redraw();
                            }
                        }
                    }

                    PhysicalKey::Code(KeyCode::ArrowRight) => {
                        if event.state == ElementState::Pressed {
                            if self.camera_select {
                                self.scene.camera.rotate_cam(true, true);
                            } else {
                                self.scene.objects[self.currently_select].rotate_obj(true, true);
                            }
                            self.redraw();
                        }
                    }

                    PhysicalKey::Code(KeyCode::ArrowLeft) => {
                        if event.state == ElementState::Pressed {
                            if self.camera_select {
                                self.scene.camera.rotate_cam(true, false);
                            } else {
                                self.scene.objects[self.currently_select].rotate_obj(true, false);
                            }
                            self.redraw();
                        }
                    }

                    PhysicalKey::Code(KeyCode::ArrowUp) => {
                        if event.state == ElementState::Pressed {
                            if self.camera_select {
                                self.scene.camera.rotate_cam(false, true);
                            } else {
                                self.scene.objects[self.currently_select].rotate_obj(false, true);
                            }
                            self.redraw();
                        }
                    }

                    PhysicalKey::Code(KeyCode::ArrowDown) => {
                        if event.state == ElementState::Pressed {
                            if self.camera_select {
                                self.scene.camera.rotate_cam(false, false);
                            } else {
                                self.scene.objects[self.currently_select].rotate_obj(false, false);
                            }
                            self.redraw();
                        }
                    }

                    PhysicalKey::Code(KeyCode::KeyS) => {
                        if event.state == ElementState::Pressed {
                            let file_path = format!("{}/screenshots_{}.ppm", self.output_folder, self.screenshots_count);

                            if write_file(file_path, &self.scene).is_err() {
                                println!("Screenshot saving fail");
                            }

                            self.screenshots_count += 1;
                        }
                    }

                    _ => {}
                }
            }

            WindowEvent::RedrawRequested => {
                if self.to_render {
                    self.scene.render();
                    self.to_render = false;
                }

                if let Some(surface) = &mut self.surface {
                    let mut buffer = surface.buffer_mut().unwrap();
                    for (i, color) in self.scene.pixel_colors.iter().enumerate() {
                        buffer[i] = color.to_u32();
                    }
                    buffer.present().unwrap();
                }
            }

            _ => {}
        }
    }
}
