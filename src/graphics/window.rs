use glfw::{Action, Context, Joystick, Key, MouseButton, SwapInterval, WindowEvent};
use std::{
    collections::{HashMap, HashSet},
    f32::consts::PI,
    path::{Path, PathBuf},
};

use crate::{graphics::window, math::matrix::Matrix4};

pub struct MouseState {
    pub mouse_buttons: HashMap<MouseButton, bool>,
    pub cursor_pos: (f64, f64),
}

pub struct Window {
    glfw: glfw::Glfw,
    window_handle: glfw::PWindow,
    events: glfw::GlfwReceiver<(f64, WindowEvent)>,
    frame_count: u32,
    pub key_pressed: HashSet<Key>,
    pub mouse_state: MouseState,
    pub joystick: Joystick,
    pub ratio: f32,
    pub proj_matrix: Matrix4<f32>,
    pub delta_time: f32,
    pub path_drop_in: Vec<PathBuf>,
}

impl Window {
    pub fn new(width: u32, height: u32, title: &str) -> Window {
        let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();

        let (mut window, events) = glfw
            .create_window(width, height, title, glfw::WindowMode::Windowed)
            .expect("Failed to create GLFW window");
        window.set_framebuffer_size_polling(true);
        window.set_key_polling(true);
        window.set_cursor_pos_polling(true);
        let joystick = glfw.get_joystick(glfw::JoystickId::Joystick1);
        glfw.set_joystick_callback(|joystick_id, event| match event {
            glfw::JoystickEvent::Connected => println!("Manette {:?} connectée", joystick_id),
            glfw::JoystickEvent::Disconnected => println!("Manette {:?} déconnectée", joystick_id),
        });
        Window {
            glfw,
            window_handle: window,
            events,
            frame_count: 0,
            key_pressed: HashSet::new(),
            mouse_state: MouseState {
                mouse_buttons: HashMap::from([
                    (MouseButton::Left, false),
                    (MouseButton::Right, false),
                    (MouseButton::Middle, false),
                ]),
                cursor_pos: (0.0, 0.0),
            },
            joystick,
            ratio: width as f32 / height as f32,
            proj_matrix: Matrix4::<f32>::perspective(
                width as f32 / height as f32,
                PI / 2.0,
                0.1,
                10000.0,
            ),
            delta_time: 0.0,
            path_drop_in: vec![],
        }
    }

    pub fn init_gl(&mut self) {
        self.window_handle.make_current();
        gl::load_with(|symbol| {
            self.window_handle
                .get_proc_address(symbol)
                .map_or(std::ptr::null(), |f| f as *const _)
        });
        self.window_handle.set_drag_and_drop_polling(true);
        self.glfw.set_swap_interval(SwapInterval::Sync(1));
    }

    pub fn should_close(&self) -> bool {
        self.window_handle.should_close()
    }

    pub fn update(&mut self) {
        self.glfw.poll_events();
        self.process_events();
        self.window_handle.swap_buffers();
    }

    fn process_events(&mut self) {
        // let mut path_buf = &self.path_drop_in;
        for (_, event) in glfw::flush_messages(&self.events) {
            match event {
                glfw::WindowEvent::FileDrop(path_buf) => {
                    let tmp = path_buf.first().unwrap();
                    self.path_drop_in.push(tmp.clone());
                    println!("Droped {}", tmp.as_os_str().display());
                }
                glfw::WindowEvent::FramebufferSize(width, height) => unsafe {
                    gl::Viewport(0, 0, width, height);
                    self.ratio = width as f32 / height as f32;
                    self.proj_matrix =
                        Matrix4::<f32>::perspective(self.ratio, PI / 2.0, 0.1, 10000.0)
                },
                glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    self.window_handle.set_should_close(true)
                }
                glfw::WindowEvent::Key(key, _, Action::Press, _) => {
                    self.key_pressed.insert(key);
                }
                glfw::WindowEvent::Key(key, _, Action::Release, _) => {
                    self.key_pressed.remove(&key);
                }
                _ => {
                    // println!("{:?}", event);
                }
            }
        }
    }

    pub fn get_time(&mut self) -> f64 {
        self.glfw.get_time()
    }

    pub fn update_fps_title(&mut self, last_time: f64) -> f64 {
        self.frame_count += 1;
        let time = self.glfw.get_time();
        if time - last_time >= 1.0 {
            let fps = self.frame_count.to_string();
            let fps_str: &str = &fps;
            self.window_handle.set_title(fps_str);
            self.frame_count = 0;
            return time;
        }
        last_time
    }

    pub fn get_size(&self) -> (i32, i32) {
        self.window_handle.get_size()
    }

    pub fn clear_frame() {
        unsafe {
            gl::ClearColor(0.0, 0.01, 0.1, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        }
    }
}
