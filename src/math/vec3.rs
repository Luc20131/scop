use std::ops::{Add, AddAssign, Sub};

use crate::math::quaternions::Quaternion;

#[derive(Debug, Copy)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Clone for Vec3 {
    fn clone(&self) -> Self {
        Vec3 {
            x: (self.x),
            y: (self.y),
            z: (self.z),
        }
    }
}

impl PartialEq for Vec3 {
    fn eq(&self, other: &Self) -> bool {
        if self.x.eq(&other.x) && self.y.eq(&other.y) && self.z.eq(&other.z) {
            return true;
        }
        false
    }
}

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// return the Vec3 argmument normalized without change it
    pub fn normalized(v: Vec3) -> Vec3 {
        let v_norm = f32::sqrt(v.x * v.x + v.y * v.y + v.z * v.z);
        Vec3 {
            x: v.x / v_norm,
            y: v.y / v_norm,
            z: v.z / v_norm,
        }
    }

    /// Normalize the concerned Vec3
    pub fn normalize(&self) -> Vec3 {
        let v_norm = f32::sqrt(self.x * self.x + self.y * self.y + self.z * self.z);
        Vec3 {
            x: self.x / v_norm,
            y: self.y / v_norm,
            z: self.z / v_norm,
        }
    }

    pub fn cross(&mut self, v2: Vec3) -> Vec3 {
        Vec3 {
            x: self.y * v2.z - v2.y * self.z,
            y: self.z * v2.x - v2.z * self.x,
            z: self.x * v2.y - v2.x * self.y,
        }
    }

    pub fn as_array(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    pub fn scalar(&mut self, scalar: f32) -> Vec3 {
        Vec3 {
            x: self.x * scalar,
            y: self.y * scalar,
            z: self.z * scalar,
        }
    }

    pub fn magnitude(&self) -> f32 {
        f32::sqrt(self.x * self.x + self.y * self.y + self.z * self.z)
    }

    pub fn q_rotate(&self, q: &Quaternion) -> Self {
        let p = Quaternion::new(0.0, self.x, self.y, self.z);
        let q_ = q.conjugate();
        let mut res = *q * p;
        res = res * q_;
        Self {
            x: res.x,
            y: res.y,
            z: res.z,
        }
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, rhs: Self) -> Self::Output {
        Vec3 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, rhs: Self) -> Self::Output {
        Vec3 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}
