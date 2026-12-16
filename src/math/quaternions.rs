use crate::math::{matrix::Matrix4, vec3::Vec3};
use std::ops::{Add, Mul, Sub};

#[derive(PartialEq, Debug, Clone, Copy)]
pub struct Quaternion {
    pub w: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Default for Quaternion {
    fn default() -> Self {
        Self {
            w: 0.0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}

impl Quaternion {
    pub fn new(w: f32, x: f32, y: f32, z: f32) -> Self {
        Self { w, x, y, z }
    }

    pub fn identity() -> Self {
        Quaternion {
            w: 0.0,
            x: 0.0,
            y: 1.0,
            z: 0.0,
        }
    }

    pub fn conjugate(&self) -> Self {
        Self {
            w: self.w,
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }

    pub fn magnitude(&self) -> f32 {
        (self.w.powi(2) + self.x.powi(2) + self.y.powi(2) + self.z.powi(2)).sqrt()
    }

    ///angle in radian
    pub fn from_angle_axis(angle: f32, axis: Vec3) -> Self {
        let half_angle = angle / 2.0;
        let sin_half = half_angle.sin();
        let norm = axis.magnitude();
        if norm == 0.0 {
            return Self {
                w: 1.0,
                x: 0.0,
                y: 0.0,
                z: 0.0,
            };
        }
        let new_axis = axis.normalize();
        let mut tmp = half_angle.cos();
        if tmp < 1e-8 {
            tmp = 0.0;
        }
        Self {
            w: tmp,
            x: new_axis.x * sin_half,
            y: new_axis.y * sin_half,
            z: new_axis.z * sin_half,
        }
    }

    pub fn to_matrix(&self) -> Matrix4<f32> {
        let w = self.w;
        let x = self.x;
        let y = self.y;
        let z = self.z;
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

    pub fn pure(&self) -> Vec3 {
        Vec3 {
            x: self.x,
            y: self.y,
            z: self.z,
        }
    }

    pub fn normalize(&mut self) -> Quaternion {
        let norm = self.magnitude();
        self.w /= norm;
        self.x /= norm;
        self.y /= norm;
        self.z /= norm;
        *self
    }

    pub fn normalized(&self) -> Quaternion {
        self.clone().normalize()
    }
}

impl Mul for Quaternion {
    type Output = Quaternion;
    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
            x: self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            z: self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
        }
    }
}

impl Add<Quaternion> for Quaternion {
    type Output = Quaternion;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            w: self.w + rhs.w,
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl Add<Vec3> for Quaternion {
    type Output = Quaternion;
    fn add(self, rhs: Vec3) -> Self::Output {
        Self {
            w: self.w,
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl Mul<f32> for Quaternion {
    type Output = Quaternion;
    fn mul(self, rhs: f32) -> Self::Output {
        Self {
            w: self.w * rhs,
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

impl Sub for Quaternion {
    type Output = Quaternion;
    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            w: self.w - rhs.w,
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

#[cfg(test)]
#[rustfmt::skip]

mod q_test {
    use std::f32::consts::PI;
    use crate::math::math_utils::radians;

use super::*;

    #[test]
    fn quaternions_creation_test() {
        assert_eq!(Quaternion::from_angle_axis(PI/2.0, Vec3 { x: 1.0, y: 0.0, z: 0.0 }), Quaternion::new(f32::sqrt(2.0)/2.0, f32::sqrt(2.0)/2.0, 0.0, 0.0));

    }
 #[test]
    fn quaternions_math_test() {
        let q1 = Quaternion::new(1.0, 0.0, 4.0, 0.0);
        let q2 = Quaternion::new(0.0, 1.0, 2.0, 9.0);
        assert_eq!(q1.conjugate(), Quaternion {w: 1.0, x: 0.0, y: -4.0, z: 0.0});
        assert_eq!(q1.magnitude(), 4.1231055);
        assert_eq!(q1 + q2, Quaternion { w: 1.0, x: 1.0, y: 6.0, z: 9.0});
        assert_eq!(q1 - q2, Quaternion { w: 1.0, x: -1.0, y: 2.0, z: -9.0 });
        assert_eq!(q1 * q2, Quaternion { w: -8.0, x: 37.0, y: 2.0, z: 5.0 });
        assert_eq!(q2 * q1, Quaternion { w: -8.0, x: -35.0, y: 2.0, z: 13.0 });

    }
    #[test]
    fn quaternions_functionnal_test() {
        let tmp = Quaternion::from_angle_axis(PI, Vec3 { x: 0.0, y: 0.0, z: 1.0 });
        assert_eq!(Vec3::new(1.0, 0.0, 0.0).q_rotate(&tmp), Vec3::new(-1.0, 0.0, 0.0), "Vector Rotation");
        let tmp_q = Quaternion::new(0.0, 0.0, 1.0, 0.0);
        let mut mat = Matrix4::identity();
        mat.translate(1.0, 0.0, 0.0);
        mat.rotate(0.0, 0.0, -90.0);
        assert_eq!(mat.to_quaternion(), tmp_q);
        assert_eq!(tmp_q.to_matrix(), mat);
    }
}
