use std::ops::{Add, Mul, Sub};

use crate::math::{matrix::Matrix4, quaternions::Quaternion, vec3::Vec3};

#[derive(PartialEq, Debug, Clone, Copy)]
pub struct DualQuaternion {
    pub real: Quaternion,
    pub dual: Quaternion,
}

impl Default for DualQuaternion {
    fn default() -> Self {
        Self {
            real: Quaternion {
                w: 0.0,
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            dual: Quaternion {
                w: 0.0,
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        }
    }
}

impl DualQuaternion {
    pub fn conjugate(&self) -> DualQuaternion {
        let q_r_ = self.real.conjugate();
        let q_d_ = self.dual.conjugate();
        Self {
            real: q_r_,
            dual: q_d_,
        }
    }
    pub fn from_coord_and_angle_axis(pos: Vec3, angle: f32, axis: Vec3) -> Self {
        let real = Quaternion::from_angle_axis(angle, axis).normalize();
        let dual = (Quaternion {
            w: 0.0,
            x: pos.x,
            y: pos.y,
            z: pos.z,
        } * real)
            * 0.5;
        Self { real, dual }
    }

    pub fn to_matrix(&self) -> Matrix4<f32> {
        let w = self.real.w;
        let x = self.real.x;
        let y = self.real.y;
        let z = self.real.z;

        let t = (self.dual * 2.0) * self.real.conjugate();
        Matrix4 {
            value: [
                1.0 - 2.0 * (y.powi(2) + z.powi(2)),
                2.0 * (x * y - w * z),
                2.0 * (x * z + w * y),
                0.0,
                2.0 * (x * y + w * z),
                1.0 - 2.0 * (x.powi(2) + z.powi(2)),
                2.0 * (y * z - w * x),
                0.0,
                2.0 * (x * z - w * y),
                2.0 * (y * z + w * x),
                1.0 - 2.0 * (x.powi(2) + y.powi(2)),
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        }
    }
}

impl Mul for DualQuaternion {
    type Output = DualQuaternion;
    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            real: self.real * rhs.real,
            dual: self.real * rhs.dual + self.dual * rhs.real,
        }
    }
}

impl Mul for &DualQuaternion {
    type Output = DualQuaternion;
    fn mul(self, rhs: &DualQuaternion) -> Self::Output {
        DualQuaternion {
            real: self.real * rhs.real,
            dual: self.real * rhs.dual + self.dual * rhs.real,
        }
    }
}

impl Add for DualQuaternion {
    type Output = DualQuaternion;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            real: self.real + rhs.real,
            dual: self.dual + rhs.dual,
        }
    }
}

impl Sub for DualQuaternion {
    type Output = DualQuaternion;
    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            real: self.real - rhs.real,
            dual: self.dual - rhs.dual,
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
