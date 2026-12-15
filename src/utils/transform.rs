use crate::{
    math::{dual_quaternions::DualQuaternion, quaternions::Quaternion, vec3::Vec3},
    utils::enums::{X_AXES, Y_AXES, Z_AXES},
};

pub struct Transform {
    pub dual_q: DualQuaternion,
    up: Vec3,
    right: Vec3,
    front: Vec3,
}

pub struct Body {
    size: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            dual_q: DualQuaternion::default(),
            up: Vec3::from(Y_AXES),
            right: Vec3::from(X_AXES),
            front: Vec3::from(Z_AXES),
        }
    }
}

impl Transform {
    fn transform(&mut self, dq: DualQuaternion) {
        self.dual_q = dq * self.dual_q * dq.conjugate();
    }
    fn rotate(&mut self, q: Quaternion) {
        self.dual_q.real = q * self.dual_q.real * q.conjugate();
    }
    fn translate(&mut self, v: Vec3) {
        self.dual_q.dual = self.dual_q.dual + v;
    }
    fn scale(&mut self, v: Vec3) {}
}
