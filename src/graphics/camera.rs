use std::collections::HashSet;

use glfw::{GamepadAxis, Joystick, Key};

use crate::math::dual_quaternions::DualQuaternion;
use crate::math::math_utils::radians;
use crate::math::matrix::Matrix4;
use crate::math::quaternions::Quaternion;
use crate::math::vec3::Vec3;
use crate::utils::movement_sys::{Movement, MovementSys};

pub struct Camera {
    pub pos: Vec3,
    pub view: Matrix4<f32>,
    pub speed: f32,
    pub proj_matrix: Matrix4<f32>,
    mv_sys: MovementSys,
}

impl Camera {
    /// init Camera at (0.0, 0.0, 0.0)
    pub fn new(proj_matrix: &Matrix4<f32>) -> Self {
        Camera {
            pos: Vec3::new(0.0, 0.0, 0.0),
            view: Matrix4::<f32>::look_at(
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            speed: 42.0,
            proj_matrix: proj_matrix.clone(),
            mv_sys: MovementSys::default(),
        }
    }

    /// change Camera orientation with Quaternion
    pub fn rotate_cam(&mut self, dq: DualQuaternion) {
        // let q = dq * self.mv_sys.d_q * dq.conjugate();
        // let p = (q.real, -q.dual.x, -q.dual.y);
    }

    pub fn update_camera_pos(&mut self) {
        // self.view = Matrix4::<f32>::look_at(
        //     self.mv_sys.pos().clone(),
        //     Vec3::new(0.0, 0.0, 1.0),
        //     self.mv_sys.up.clone(),
        // );
    }

    pub fn move_cam(&mut self, pos: Vec3, angles: f32, axis: Vec3) {
        let mut tmp = DualQuaternion::from_coord_and_angle_axis(pos, angles, axis);
        self.rotate_cam(tmp);
        tmp.real.normalize();
        tmp.dual.normalize();
        // self.mv_sys.up.q_rotate(&tmp.real);
        // self.mv_sys.front.q_rotate(&tmp.real);
        // self.mv_sys.right.q_rotate(&tmp.real);
    }

    pub fn input_check(&mut self, keys_state: &HashSet<Key>, joystick: &Joystick, delta_time: f32) {
        // if keys_state.contains(&self.mv_sys.binds.rotate_positive_y) {
        //     self.move_cam(
        //         self.mv_sys.pos(),
        //         radians(self.mv_sys.d_q.real.y + 1.0 * delta_time),
        //         self.mv_sys.up,
        //     );
        // } else if joystick.is_present() {
        //     let right_x = joystick.get_axes()[GamepadAxis::AxisLeftY as usize];
        //     if right_x > 0.2 {
        //         self.pos.z += self.speed * delta_time;
        //     }
        // }
        // if keys_state.contains(&self.mv_sys.binds.rotate_negative_y) {
        //     self.move_cam(
        //         self.mv_sys.pos(),
        //         radians(self.mv_sys.d_q.real.y - 1.0 * delta_time),
        //         self.mv_sys.up,
        //     );
        //     println!("{:?}", self.view);
        // } else if joystick.is_present() {
        //     let right_x = joystick.get_axes()[GamepadAxis::AxisLeftY as usize];
        //     if right_x > 0.2 {
        //         self.pos.z += self.speed * delta_time;
        //     }
        // }

        // if keys_state.contains(&self.binding.forward) {
        //     self.pos.z -= self.speed * delta_time;
        // } else if joystick.is_present() {
        //     let right_x = joystick.get_axes()[GamepadAxis::AxisLeftY as usize];
        //     if right_x < -0.2 {
        //         self.pos.z -= self.speed * delta_time;
        //     }
        // }
        // if keys_state.contains(&self.binding.down) {
        //     self.pos.y -= self.speed * delta_time;
        // }
        // if keys_state.contains(&self.binding.up) {
        //     self.pos.y += self.speed * delta_time;
        // }
        // if keys_state.contains(&self.binding.left) {
        //     self.pos.x += self.speed * delta_time;
        // } else if joystick.is_present() {
        //     let right_x = joystick.get_axes()[GamepadAxis::AxisLeftX as usize];
        //     if right_x > 0.2 {
        //         self.pos.x += self.speed * delta_time;
        //     }
        // }
        // if keys_state.contains(&self.binding.right) {
        //     self.pos.x -= self.speed * delta_time;
        // } else if joystick.is_present() {
        //     let right_x = joystick.get_axes()[GamepadAxis::AxisLeftX as usize];
        //     if right_x < -0.2 {
        //         self.pos.x -= self.speed * delta_time;
        //     }
        // }
        // if keys_state.contains(&self.binding.rotate_positive_y) {
        //     self.rotate_y(radians(15.0) * delta_time);
        //     self.rl_front.q_rotate(&self.q_front);
        //     self.rl_up.q_rotate(&self.q_front);
        //     self.rl_right.q_rotate(&self.q_front);
        //     self.view = Matrix4::<f32>::look_at(
        //         self.pos.clone(),
        //         Vec3::new(0.0, 0.0, 0.0),
        //         self.rl_up.clone(),
        //     );
        // } else if joystick.is_present() {
        //     let right_y = joystick.get_axes()[GamepadAxis::AxisRightX as usize];
        //     // if right_y > 0.2 {
        //     //     self.yaw += self.speed * delta_time;
        //     // }
        // }
        // if keys_state.contains(&self.binding.rotate_negative_y) {
        //     self.rotate_y(-(radians(15.0) * delta_time));
        //     // self.pos = self.q_front.pure();
        //     self.front.q_rotate(&self.q_front);
        //     self.view = Matrix4::<f32>::look_at(
        //         self.pos.clone(),
        //         self.pos.clone() + self.front.clone(),
        //         self.up.clone(),
        //     );
        //     println!("{:?}", self.view);
        // } else if joystick.is_present() {
        //     let right_y = joystick.get_axes()[GamepadAxis::AxisRightX as usize];
        //     // if right_y < -0.2 {
        //     //     self.yaw -= self.speed * delta_time;
        //     // }
        // }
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
