use crate::math::vec3::Vec3;

#[derive(PartialEq)]
pub enum Render {
    GrayShader,
    TextureShader,
    LightShader,
    OtherShader1,
    OtherShader2,
    OtherShader3,
    OtherShader4,
}

pub const Y_AXES: Vec3 = Vec3 {
    x: 0.0,
    y: 1.0,
    z: 0.0,
};

pub const X_AXES: Vec3 = Vec3 {
    x: 1.0,
    y: 0.0,
    z: 0.0,
};

pub const Z_AXES: Vec3 = Vec3 {
    x: 0.0,
    y: 1.0,
    z: 0.0,
};
