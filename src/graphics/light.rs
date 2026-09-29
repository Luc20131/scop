use std::path::Path;

use crate::{
    graphics::{camera::Camera, mesh::Mesh, model::Model, shaders::Shader},
    math::{matrix::Matrix4, vec3::Vec3},
    parsers::{mtl_parser::RGB, obj_parser::ObjFile},
};

#[derive(Debug, Clone)]
pub struct Light {
    color: RGB,
    model: Model,
    pub pos: Vec3,
    shader: Shader,
    directionnal: bool,
    dir: Vec3,
}

impl Light {
    pub fn new(shader: Shader) -> Self {
        Self {
            color: RGB::default(),
            pos: Vec3::new(100.0, 10.0, 100.0),
            model: ObjFile::new(Path::new(
                "resources/edison-light-bulb/source/bolb/bolb.obj",
            ))
            .unwrap()
            .model,
            // mesh: Mesh::default(),
            shader,
            directionnal: false,
            dir: Vec3::new(0.0, -1.0, -1.0),
        }
    }

    pub fn draw(&mut self, camera: &Camera, mut proj_matrix: Matrix4<f32>) {
        proj_matrix.translate(self.pos.x, self.pos.y, self.pos.z);
        self.model.draw(&mut self.shader, camera, proj_matrix);
    }

    pub fn color(&self) -> RGB {
        self.color
    }

    pub fn change_light_color(&mut self, color: RGB) {
        self.color = color;
    }
}
