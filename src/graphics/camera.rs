use std::collections::HashMap;

use glfw::{GamepadAxis, GamepadState, Joystick, Key};

use crate::graphics::window::Window;
use crate::math::math_utils::radians;
use crate::math::matrix::Matrix4;
use crate::math::vec3::Vec3;

pub struct CamKeyBinding {
    pub forward: Key,
    pub backward: Key,
    pub right: Key,
    pub left: Key,
    pub up: Key,
    pub down: Key,
    pub rotate_right_y: Key,
    pub rotate_left_y: Key,
    pub rotate_up: Key,
    pub rotate_down: Key,
    pub rotate_right_z: Key,
    pub rotate_left_z: Key,
}

pub struct Camera {
    pub pos: Vec3,
    front: Vec3,
    up: Vec3,
    pub view: Matrix4<f32>,
    pub pitch: f32,
    pub roll: f32,
    pub yaw: f32,
    pub binding: CamKeyBinding,
    pub speed: f32,
}

impl Camera {
    /// init Camera at (0.0, 0.0, 0.0)
    pub fn new(window: &mut Window) -> Self {
        window.keys_state.insert(Key::W, false);
        window.keys_state.insert(Key::S, false);
        window.keys_state.insert(Key::A, false);
        window.keys_state.insert(Key::D, false);
        window.keys_state.insert(Key::Space, false);
        window.keys_state.insert(Key::LeftShift, false);
        window.keys_state.insert(Key::Right, false);
        window.keys_state.insert(Key::Left, false);
        window.keys_state.insert(Key::Up, false);
        window.keys_state.insert(Key::Down, false);
        window.keys_state.insert(Key::Z, false);
        window.keys_state.insert(Key::X, false);
        Camera {
            pos: Vec3::new(0.0, 0.0, 1.0),
            front: Vec3::new(0.0, 0.0, -1.0),
            up: Vec3::new(0.0, 1.0, 0.0),
            view: Matrix4::<f32>::look_at(
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            roll: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            binding: CamKeyBinding {
                forward: Key::W,
                backward: Key::S,
                right: Key::A,
                left: Key::D,
                up: Key::Space,
                down: Key::LeftShift,
                rotate_right_y: Key::Right,
                rotate_left_y: Key::Left,
                rotate_up: Key::Up,
                rotate_down: Key::Down,
                rotate_right_z: Key::Z,
                rotate_left_z: Key::X,
            },
            speed: 42.0,
        }
    }

    /// Set Camera pos in <pos>
    pub fn set_pos(&mut self, pos: Vec3) {
        self.pos = pos;
        self.view = Matrix4::<f32>::look_at(self.pos.clone(), self.front.clone(), self.up.clone());
    }

    /// change Camera orientation
    pub fn rotate_cam(&mut self, angles: Vec3) {
        self.pitch = angles.x;
        self.yaw = angles.y;
        // let roll = angles.z;

        let p = Vec3 {
            x: f32::cos(radians(self.yaw)) * f32::cos(radians(self.pitch)),
            y: f32::sin(radians(self.pitch)),
            z: f32::sin(radians(self.yaw)) * f32::cos(radians(self.pitch)),
        };
        self.front = Vec3::normalized(p);

        self.view = Matrix4::<f32>::look_at(
            self.pos.clone(),
            self.pos.clone() + self.front.clone(),
            self.up.clone(),
        );
    }

    pub fn update_camera_pos(&mut self) {
        let p = Vec3 {
            x: f32::cos(radians(self.yaw)) * f32::cos(radians(self.pitch)),
            y: f32::sin(radians(self.pitch)),
            z: f32::sin(radians(self.yaw)) * f32::cos(radians(self.pitch)),
        };
        self.front = Vec3::normalized(p);

        self.view = Matrix4::<f32>::look_at(
            self.pos.clone(),
            self.pos.clone() + self.front.clone(),
            self.up.clone(),
        );
    }

    pub fn move_cam(&mut self, pos: Vec3, angles: Vec3) {
        self.pos = pos;
        self.rotate_cam(angles);
    }

    pub fn input_check(
        &mut self,
        keys_state: &HashMap<Key, bool>,
        joystick: Joystick,
        delta_time: f32,
    ) {
        if *(keys_state.get(&self.binding.backward).unwrap()) {
            self.pos.z += self.speed * delta_time;
        } else if joystick.is_present() {
            let right_x = joystick.get_axes()[GamepadAxis::AxisLeftY as usize];
            if right_x > 0.2 {
                self.pos.z += self.speed * delta_time;
            }
        }

        if *(keys_state.get(&self.binding.forward).unwrap()) {
            self.pos.z -= self.speed * delta_time;
        } else if joystick.is_present() {
            let right_x = joystick.get_axes()[GamepadAxis::AxisLeftY as usize];
            if right_x < -0.2 {
                self.pos.z -= self.speed * delta_time;
            }
        }
        if *(keys_state.get(&self.binding.down).unwrap()) {
            self.pos.y -= self.speed * delta_time;
        }
        if *(keys_state.get(&self.binding.up).unwrap()) {
            self.pos.y += self.speed * delta_time;
        }
        if *(keys_state.get(&self.binding.left).unwrap()) {
            self.pos.x += self.speed * delta_time;
        } else if joystick.is_present() {
            let right_x = joystick.get_axes()[GamepadAxis::AxisLeftX as usize];
            if right_x > 0.2 {
                self.pos.x += self.speed * delta_time;
            }
        }
        if *(keys_state.get(&self.binding.right).unwrap()) {
            self.pos.x -= self.speed * delta_time;
        } else if joystick.is_present() {
            let right_x = joystick.get_axes()[GamepadAxis::AxisLeftX as usize];
            if right_x < -0.2 {
                self.pos.x -= self.speed * delta_time;
            }
        }
        if *(keys_state.get(&self.binding.rotate_right_y).unwrap()) {
            self.yaw -= self.speed * delta_time;
        } else if joystick.is_present() {
            let right_y = joystick.get_axes()[GamepadAxis::AxisRightX as usize];
            if right_y > 0.2 {
                self.yaw += self.speed * delta_time;
            }
        }
        if *(keys_state.get(&self.binding.rotate_left_y).unwrap()) {
            self.yaw += self.speed * delta_time;
        } else if joystick.is_present() {
            let right_y = joystick.get_axes()[GamepadAxis::AxisRightX as usize];
            if right_y < -0.2 {
                self.yaw -= self.speed * delta_time;
            }
        }
        if *(keys_state.get(&self.binding.rotate_right_z).unwrap()) {
            self.pitch -= self.speed * delta_time;
        }
        if *(keys_state.get(&self.binding.rotate_left_z).unwrap()) {
            self.pitch += self.speed * delta_time;
        }
    }

    // TODO zoom and camera translation
}

// impl Default for Camera {
//     fn default() -> Self {
//         Self::new()
//     }
// }
