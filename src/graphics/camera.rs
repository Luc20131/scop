use std::collections::HashSet;

use glfw::{GamepadAxis, Joystick, Key};

use crate::math::math_utils::radians;
use crate::math::matrix::Matrix4;
use crate::math::vec3::Vec3;
use crate::utils::movement_sys::{Movement, MovementSys};

pub struct Camera {
    pub pos: Vec3,
    pub view: Matrix4<f32>,
    pub speed: f32,
    pub proj_matrix: Matrix4<f32>,
    mv_sys: MovementSys,
}

// impl Movement for Camera {
//     fn get_q(&self) -> Quaternion {
//         self.mv_sys.
//     }
//     fn get_w(&self) -> f32 {
//         self.q_front.w
//     }
//     fn get_x(&self) -> f32 {
//         self.q_front.x
//     }
//     fn get_y(&self) -> f32 {
//         self.q_front.y
//     }
//     fn get_z(&self) -> f32 {
//         self.q_front.z
//     }
//     fn get_y_axis(&self) -> Vec3 {
//         self.rl_up
//     }
//     fn get_x_axis(&self) -> Vec3 {
//         self.rl_right
//     }
//     fn get_z_axis(&self) -> Vec3 {
//         self.rl_front
//     }
//     fn set_q(&mut self, q: Quaternion) {
//         self.q_front = q;
//     }
//     fn set_w(&mut self, w: f32) {
//         self.q_front.w = w;
//     }
//     fn set_x(&mut self, x: f32) {
//         self.q_front.x = x;
//     }
//     fn set_y(&mut self, y: f32) {
//         self.q_front.y = y;
//     }
//     fn set_z(&mut self, z: f32) {
//         self.q_front.z = z;
//     }
// }
// impl Default for Camera {
//     fn default() -> Self {
//         Self::new(Matrix4::<f32>::perspective(
//             1920 as f32 / 1080 as f32,
//             PI / 2.0,
//             0.1,
//             10000.0,
//         ))
//     }
// }

impl Camera {
    /// init Camera at (0.0, 0.0, 0.0)
    pub fn new(proj_matrix: &Matrix4<f32>) -> Self {
        Camera {
            pos: Vec3::new(0.0, 0.0, 0.0),
            view: Matrix4::<f32>::look_at(
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            speed: 42.0,
            proj_matrix: proj_matrix.clone(),
            mv_sys: MovementSys::default(),
        }
    }

    /// Set Camera pos in ```pos```
    // pub fn set_pos(&mut self, pos: Vec3) {
    //     self.pos = pos;
    //     self.view = Matrix4::<f32>::look_at(self.pos.clone(), self.front.clone(), self.up.clone());
    // }

    /// change Camera orientation
    pub fn rotate_cam(&mut self, angles: Vec3) {
        // self.pitch = angles.x;
        // self.yaw = angles.y;
        // // let roll = angles.z;

        // let p = Vec3 {
        //     x: f32::cos(radians(self.yaw)) * f32::cos(radians(self.pitch)),
        //     y: f32::sin(radians(self.pitch)),
        //     z: f32::sin(radians(self.yaw)) * f32::cos(radians(self.pitch)),
        // };

        // self.view = Matrix4::<f32>::look_at(
        //     self.pos.clone(),
        //     self.pos.clone() + front.clone(),
        //     self.up.clone(),
        // );
    }

    pub fn update_camera_pos(&mut self) {
        // self.view = Matrix4::<f32>::look_at(
        //     self.pos.clone(),
        //     Vec3::new(0.0, 0.0, 0.0),
        //     self.rl_up.clone(),
        // );
    }

    pub fn move_cam(&mut self, pos: Vec3, angles: Vec3) {
        self.rotate_cam(angles);
        self.pos = pos;
    }

    pub fn input_check(&mut self, keys_state: &HashSet<Key>, joystick: &Joystick, delta_time: f32) {
        if keys_state.contains(&self.binding.backward) {
            self.pos.z += self.speed * delta_time;
        } else if joystick.is_present() {
            let right_x = joystick.get_axes()[GamepadAxis::AxisLeftY as usize];
            if right_x > 0.2 {
                self.pos.z += self.speed * delta_time;
            }
        }

        if keys_state.contains(&self.binding.forward) {
            self.pos.z -= self.speed * delta_time;
        } else if joystick.is_present() {
            let right_x = joystick.get_axes()[GamepadAxis::AxisLeftY as usize];
            if right_x < -0.2 {
                self.pos.z -= self.speed * delta_time;
            }
        }
        if keys_state.contains(&self.binding.down) {
            self.pos.y -= self.speed * delta_time;
        }
        if keys_state.contains(&self.binding.up) {
            self.pos.y += self.speed * delta_time;
        }
        if keys_state.contains(&self.binding.left) {
            self.pos.x += self.speed * delta_time;
        } else if joystick.is_present() {
            let right_x = joystick.get_axes()[GamepadAxis::AxisLeftX as usize];
            if right_x > 0.2 {
                self.pos.x += self.speed * delta_time;
            }
        }
        if keys_state.contains(&self.binding.right) {
            self.pos.x -= self.speed * delta_time;
        } else if joystick.is_present() {
            let right_x = joystick.get_axes()[GamepadAxis::AxisLeftX as usize];
            if right_x < -0.2 {
                self.pos.x -= self.speed * delta_time;
            }
        }
        if keys_state.contains(&self.binding.rotate_positive_y) {
            self.rotate_y(radians(15.0) * delta_time);
            self.rl_front.q_rotate(&self.q_front);
            self.rl_up.q_rotate(&self.q_front);
            self.rl_right.q_rotate(&self.q_front);
            self.view = Matrix4::<f32>::look_at(
                self.pos.clone(),
                Vec3::new(0.0, 0.0, 0.0),
                self.rl_up.clone(),
            );
        } else if joystick.is_present() {
            let right_y = joystick.get_axes()[GamepadAxis::AxisRightX as usize];
            // if right_y > 0.2 {
            //     self.yaw += self.speed * delta_time;
            // }
        }
        if keys_state.contains(&self.binding.rotate_negative_y) {
            self.rotate_y(-(radians(15.0) * delta_time));
            // self.pos = self.q_front.pure();
            self.front.q_rotate(&self.q_front);
            self.view = Matrix4::<f32>::look_at(
                self.pos.clone(),
                self.pos.clone() + self.front.clone(),
                self.up.clone(),
            );
            println!("{:?}", self.view);
        } else if joystick.is_present() {
            let right_y = joystick.get_axes()[GamepadAxis::AxisRightX as usize];
            // if right_y < -0.2 {
            //     self.yaw -= self.speed * delta_time;
            // }
        }
        // if keys_state.contains(&self.binding.rotate_positive_z) {
        //     self.rotate_z(self.speed * delta_time);
        // }
        // if keys_state.contains(&self.binding.rotate_negative_z) {
        //     self.rotate_z(-(self.speed * delta_time));
        // }
        // if keys_state.contains(&self.binding.reset_pos) {
        //     self.pos = Vec3 {
        //         x: 0.0,
        //         y: 0.0,
        //         z: 0.0,
        //     };
        // }
    }

    // TODO zoom and camera translation
}
