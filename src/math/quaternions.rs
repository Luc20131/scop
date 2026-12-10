use crate::math::{matrix::Matrix4, vec3::Vec3};

#[derive(PartialEq, Debug, Clone, Copy)]
pub struct Quaternion {
    pub w: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Quaternion {
    pub fn new(w: f32, x: f32, y: f32, z: f32) -> Self {
        Self { w, x, y, z }
    }

    pub fn add(&self, other: Quaternion) -> Self {
        Self {
            w: self.w + other.w,
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }

    pub fn subtract(&self, other: Quaternion) -> Self {
        Self {
            w: self.w - other.w,
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }

    pub fn multiply(&self, other: Quaternion) -> Self {
        Self {
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
            x: self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            y: self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z: self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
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
}

impl Mul for Quaternion {
    type Output = Quaternion;
    fn mul(self, rhs: Self) -> Self::Output {
        let tmp: Self = self.multiply(rhs);
        tmp
    }
}

#[cfg(test)]
use std::f32::consts::PI;
use std::{ops::Mul, process::Output};
#[test]
#[rustfmt::skip]

fn quaternions_test() {
    let q1 = Quaternion::new(1.0, 0.0, 4.0, 0.0);
    let q2 = Quaternion::new(0.0, 1.0, 2.0, 9.0);
    assert_eq!(q1.multiply(q2), Quaternion { w: -8.0, x: 37.0, y: 2.0, z: 5.0 });
    assert_eq!(q2.multiply(q1), Quaternion { w: -8.0, x: -35.0, y: 2.0, z: 13.0 });
    assert_eq!(q1.add(q2), Quaternion { w: 1.0, x: 1.0, y: 6.0, z: 9.0});
    assert_eq!(q1.subtract(q2), Quaternion { w: 1.0, x: -1.0, y: 2.0, z: -9.0 });
    assert_eq!(q1.conjugate(), Quaternion {w: 1.0, x: 0.0, y: -4.0, z: 0.0});
    assert_eq!(q1.magnitude(), 4.1231055);
    assert_eq!(Quaternion::from_angle_axis(PI/2.0, Vec3 { x: 1.0, y: 0.0, z: 0.0 }), Quaternion::new(f32::sqrt(2.0)/2.0, f32::sqrt(2.0)/2.0, 0.0, 0.0));
    let tmp = Quaternion::from_angle_axis(PI, Vec3 { x: 0.0, y: 0.0, z: 1.0 });
    assert_eq!(Vec3::new(1.0, 0.0, 0.0).q_rotate(&tmp), Vec3::new(-1.0, 0.0, 0.0));
}
