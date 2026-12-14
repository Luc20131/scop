use glfw::Key;

use crate::utils::enums::{X_AXES, Y_AXES, Z_AXES};

pub struct MovementSys {
    pub binds: MovingKeyBindings,
}

impl Default for MovementSys {
    fn default() -> Self {
        Self {
            binds: MovingKeyBindings::default(),
        }
    }
}

impl Movement for MovementSys {
    // fn transform(&mut self, dq: &DualQuaternion) {
    //     let dq_ = self.d_q.conjugate();
    //     self.d_q = dq * &self.d_q * dq_;
    // }
    // fn rotate(&mut self, q: &Quaternion) {
    //     let q1 = q.normalized();
    //     let q1_ = q1.conjugate();
    //     self.d_q.real = q1 * self.d_q.real * q1_;
    // }
    // fn translate(&mut self, v: Vec3) {}
    // fn pos(&self) -> Vec3 {
    //     self.d_q.dual.pure()
    // }
}

pub struct MovingKeyBindings {
    pub forward: Key,
    pub backward: Key,
    pub right: Key,
    pub left: Key,
    pub up: Key,
    pub down: Key,
    pub rotate_positive_y: Key,
    pub rotate_negative_y: Key,
    pub rotate_positive_x: Key,
    pub rotate_negative_x: Key,
    pub rotate_positive_z: Key,
    pub rotate_negative_z: Key,
}

impl Default for MovingKeyBindings {
    fn default() -> Self {
        MovingKeyBindings {
            forward: Key::W,
            backward: Key::S,
            right: Key::A,
            left: Key::D,
            up: Key::Space,
            down: Key::LeftShift,
            rotate_positive_y: Key::Right,
            rotate_negative_y: Key::Left,
            rotate_positive_x: Key::Up,
            rotate_negative_x: Key::Down,
            rotate_positive_z: Key::Z,
            rotate_negative_z: Key::X,
        }
    }
}

pub trait Movement {}
