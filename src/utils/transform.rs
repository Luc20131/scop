use crate::{
    math::{
        dual_quaternions::DualQuaternion, matrix::Matrix4, quaternions::Quaternion, vec3::Vec3,
    },
    utils::enums::{X_AXES, Y_AXES, Z_AXES},
};

pub struct Transform {
    pub rotation: Quaternion,
    pub pos: Vec3,
    pub up: Vec3,
    pub right: Vec3,
    pub front: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            rotation: Quaternion::identity(),
            pos: Vec3::new(0.0, 0.0, 0.0),
            up: Vec3::from(Y_AXES),
            right: Vec3::from(X_AXES),
            front: Vec3::from(Z_AXES),
        }
    }
}

impl Transform {
    // fn transform(&mut self, pos: Vec3, axis: Vec3, angle: f32) {
    //     let dq = DualQuaternion::from_coord_and_angle_axis(pos, angle, axis);

    //     self_dq = dq * self_dq * dq.conjugate();
    //     self.rotation = self_dq.real;
    //     self.pos = self_dq.dual.pure();
    // }

    pub fn rotate(&mut self, q: Quaternion) {
        self.rotation = q * self.rotation * q.conjugate();
    }
    pub fn translate(&mut self, v: Vec3) {
        self.pos += v;
    }
    pub fn scale(&mut self, v: Vec3) {}
    #[rustfmt::skip]
    pub fn to_matrix(&self) -> Matrix4<f32> {
        let mut mat = self.rotation.to_matrix();
        mat.translate_v(self.pos);
        mat
    }
}
