use std::collections::HashMap;

use crate::{
    graphics::{camera::Camera, mesh::Mesh, shaders::Shader, texture::Texture},
    math::{matrix::Matrix4, vec3::Vec3},
    parsers::mtl_parser::{Material, MtlFile},
};

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Model {
    pub meshes: Vec<Mesh>,
    pub textures: Vec<Texture>,
    pub mtl_file: Vec<MtlFile>,
    pub materials: HashMap<String, Material>,
    pub render_type: u32,
    pub transform_matrix: Matrix4<f32>,
    pub middle_offset: Vec3,
    pub bounding_box: Vec3,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            meshes: vec![],
            textures: vec![],
            mtl_file: vec![],
            render_type: gl::TRIANGLES,
            materials: HashMap::new(),
            transform_matrix: Matrix4::identity(),
            middle_offset: Vec3::new(0.0, 0.0, 0.0),
            bounding_box: Vec3::new(0.0, 0.0, 0.0),
        }
    }
}

impl Model {
    pub fn draw(&mut self, shader: &mut Shader, camera: &Camera) {
        for mesh in &mut self.meshes {
            mesh.draw(
                self.render_type,
                shader,
                camera,
                self.transform_matrix.clone(),
            );
        }
        self.transform_matrix = Matrix4::identity();
    }
}
