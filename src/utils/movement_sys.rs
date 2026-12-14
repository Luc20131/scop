use glfw::Key;

use crate::{
    math::{dual_quaternions::DualQuaternion, quaternions::Quaternion, vec3::Vec3},
    utils::enums::{X_AXES, Y_AXES, Z_AXES},
};

pub struct MovementSys {
    pub d_q: DualQuaternion,
    pub binds: MovingKeyBindings,
    up: Vec3,
    right: Vec3,
    front: Vec3,
}

impl Default for MovementSys {
    fn default() -> Self {
        Self {
            d_q: DualQuaternion {
                real: Quaternion::new(0.0, 0.0, 0.0, 0.0),
                dual: Quaternion::new(0.0, 0.0, 0.0, 0.0),
            },
            binds: MovingKeyBindings::default(),
            up: Vec3::from(Y_AXES),
            right: Vec3::from(X_AXES),
            front: Vec3::from(Z_AXES),
        }
    }
}

impl Movement for MovementSys {
    fn transform(&mut self, dq: DualQuaternion) {
        let dq_ = self.d_q.conjugate();
        self.d_q = dq * self.d_q * dq_;
    }
    fn rotate(&mut self, q: &Quaternion) {
        let q1 = q.normalized();
        let q1_ = q1.conjugate();
        self.d_q.real = q1 * self.d_q.real * q1_;
    }
    fn translate(&mut self, v: Vec3) {}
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

pub trait Movement {
    fn translate(&mut self, v: Vec3);
    fn rotate(&mut self, q: &Quaternion);
    fn transform(&mut self, d_q: DualQuaternion);
    // fn get_q(&self) -> Quaternion;
    // fn get_w(&self) -> f32;
    // fn get_x(&self) -> f32;
    // fn get_y(&self) -> f32;
    // fn get_z(&self) -> f32;
    // fn get_y_axis(&self) -> Vec3;
    // fn get_x_axis(&self) -> Vec3;
    // fn get_z_axis(&self) -> Vec3;
    // fn get_up_axis(&self) -> Vec3;
    // fn get_right_axis(&self) -> Vec3;
    // fn get_front_axis(&self) -> Vec3;
    // fn set_q(&mut self, q: Quaternion);
    // fn set_w(&mut self, w: f32);
    // fn set_x(&mut self, x: f32);
    // fn d_q.q_d.y(&mut self, y: f32);
    // fn set_z(&mut self, z: f32);
    // fn set_y_axis(&mut self, axis: Vec3);
    // fn set_x_axis(&mut self, axis: Vec3);
    // fn set_z_axis(&mut self, axis: Vec3);
    // fn set_up_axis(&mut self, axis: Vec3);
    // fn set_right_axis(&mut self, axis: Vec3);
    // fn set_front_axis(&mut self, axis: Vec3);
    // fn move_x(&mut self, distance: f32) {
    //     self.set_x(self.get_x() + distance);
    // }
    // fn move_z(&mut self, distance: f32) {
    //     self.set_z(self.get_z() + distance);
    // }
    // fn rotate_y(&mut self, angle: f32) {
    //     let q1 = self.get_q();
    //     let q2 = Quaternion::from_angle_axis(angle, self.get_y_axis());
    //     self.set_q(q2 * q1 * q2.conjugate());
    // }
    // fn rotate_x(&mut self, angle: f32) {
    //     let q1 = self.get_q();
    //     let q2 = Quaternion::from_angle_axis(angle, self.get_x_axis());
    //     self.set_q(q2 * q1 * q2.conjugate());
    // }
    // fn rotate_z(&mut self, angle: f32) {
    //     let q1 = self.get_q();
    //     let q2 = Quaternion::from_angle_axis(angle, self.get_z_axis());
    //     self.set_q(q2 * q1 * q2.conjugate());
    // }
}
