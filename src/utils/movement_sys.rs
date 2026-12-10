use glfw::Key;

use crate::math::{quaternions::Quaternion, vec3::Vec3};

pub struct MovementSys {
    q: Quaternion,
    binds: MovingKeyBindings,
}

impl Movement for MovementSys {
    fn get_q(&self) -> Quaternion {
        self.q
    }
    fn get_w(&self) -> f32 {
        self.q.w
    }
    fn get_x(&self) -> f32 {
        self.q.x
    }
    fn get_y(&self) -> f32 {
        self.q.y
    }
    fn get_z(&self) -> f32 {
        self.q.z
    }
    fn set_q(&mut self, q: Quaternion) {
        self.q = q;
    }
    fn set_w(&mut self, w: f32) {
        self.q.w = w;
    }
    fn set_x(&mut self, x: f32) {
        self.q.x = x;
    }
    fn set_y(&mut self, y: f32) {
        self.q.y = y;
    }
    fn set_z(&mut self, z: f32) {
        self.q.z = z;
    }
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
    fn get_q(&self) -> Quaternion;
    fn get_w(&self) -> f32;
    fn get_x(&self) -> f32;
    fn get_y(&self) -> f32;
    fn get_z(&self) -> f32;
    fn set_q(&mut self, q: Quaternion);
    fn set_w(&mut self, w: f32);
    fn set_x(&mut self, x: f32);
    fn set_y(&mut self, y: f32);
    fn set_z(&mut self, z: f32);

    fn move_y(&mut self, distance: f32) {
        self.set_y(self.get_y() + distance);
    }
    fn move_x(&mut self, distance: f32) {
        self.set_x(self.get_x() + distance);
    }
    fn move_z(&mut self, distance: f32) {
        self.set_z(self.get_z() + distance);
    }
    fn rotate_y(&mut self, angle: f32) {
        let q1 = self.get_q();
        let q2 = Quaternion::from_angle_axis(
            angle,
            Vec3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
        );
        self.set_q(q2.multiply(q1).multiply(q2.conjugate()));
    }
    fn rotate_x(&mut self, angle: f32) {
        let q1 = self.get_q();
        let q2 = Quaternion::from_angle_axis(
            angle,
            Vec3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        );
        self.set_q(q2.multiply(q1).multiply(q2.conjugate()));
    }
    fn rotate_z(&mut self, angle: f32) {
        let q1 = self.get_q();
        let q2 = Quaternion::from_angle_axis(
            angle,
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        );
        self.set_q(q2.multiply(q1).multiply(q2.conjugate()));
    }
}
