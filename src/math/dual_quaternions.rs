use crate::math::quaternions::Quaternion;

#[derive(PartialEq, Debug, Clone, Copy)]
pub struct DualQuaternion {
    pub q_r: Quaternion,
    pub q_d: Quaternion,
}

impl DualQuaternion {
    fn multiply(&self, q2: DualQuaternion) -> Self {
        Self {
            q_r: self.q_r.multiply(q2.q_r),
            q_d: self.q_r * q2.q_d + self.q_d * q2.q_r,
        }
    }
}

// #[cfg(test)]
// use std::f32::consts::PI;
// #[test]
// #[rustfmt::skip]

// fn quaternions_test() {
//     let q1 = Quaternion::new(1.0, 0.0, 4.0, 0.0);
//     let q2 = Quaternion::new(0.0, 1.0, 2.0, 9.0);
//     assert_eq!(q1.multiply(q2), Quaternion { w: -8.0, x: 37.0, y: 2.0, z: 5.0 });
//     assert_eq!(q2.multiply(q1), Quaternion { w: -8.0, x: -35.0, y: 2.0, z: 13.0 });
//     assert_eq!(q1.add(q2), Quaternion { w: 1.0, x: 1.0, y: 6.0, z: 9.0});
//     assert_eq!(q1.subtract(q2), Quaternion { w: 1.0, x: -1.0, y: 2.0, z: -9.0 });
//     assert_eq!(q1.conjugate(), Quaternion {w: 1.0, x: 0.0, y: -4.0, z: 0.0});
//     assert_eq!(q1.magnitude(), 4.1231055);
//     assert_eq!(Quaternion::from_angle_axis(PI/2.0, Vec3 { x: 1.0, y: 0.0, z: 0.0 }), Quaternion::new(f32::sqrt(2.0)/2.0, f32::sqrt(2.0)/2.0, 0.0, 0.0));
//     let tmp = Quaternion::from_angle_axis(PI, Vec3 { x: 0.0, y: 0.0, z: 1.0 });
//     assert_eq!(Vec3::new(1.0, 0.0, 0.0).q_rotate(&tmp), Vec3::new(-1.0, 0.0, 0.0));
// }
