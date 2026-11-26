use std::path::Path;

use crate::{
    graphics::{camera::Camera, model::Model, shaders::Shader},
    math::vec3::Vec3,
    parsers::{mtl_parser::RGB, obj_parser::ObjFile},
};

#[derive(Debug, Clone)]
pub struct Light {
    // color: RGB,
    pub model: Model,
    pub pos: Vec3,
    shader: Shader,
    pub linear: f32,
    pub quadratic: f32,
    pub ambient: RGB,
    pub diffuse: RGB,
    pub specular: RGB,
    // directionnal: bool,
    // dir: Vec3,
}

impl Light {
    pub fn new(shader: Shader) -> Self {
        Self {
            // color: RGB::default(),
            pos: Vec3::new(0.0, 10.0, 0.0),
            model: ObjFile::new(Path::new(
                "resources/edison-light-bulb/source/bolb/bolb.obj",
            ))
            .unwrap()
            .model,
            shader,
            linear: 0.000007,
            quadratic: 0.000004,
            ambient: RGB::default(),
            diffuse: RGB::default(),
            specular: RGB::default(),
            // directionnal: false,
            // dir: Vec3::new(0.0, -1.0, -1.0),
        }
    }

    pub fn draw(&mut self, camera: &Camera) {
        // self.model
        //     .transform_matrix
        //     .translate(self.pos.x, self.pos.y, self.pos.z);
        self.model.draw(&mut self.shader, camera);
    }

    pub fn ambient(&self) -> RGB {
        self.ambient
    }

    pub fn change_light_color(&mut self, color: RGB) {
        self.ambient = color;
    }
}
