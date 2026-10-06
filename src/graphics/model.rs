use std::collections::HashMap;

use crate::{
    graphics::{camera::Camera, mesh::Mesh, shaders::Shader, texture::Texture},
    math::matrix::Matrix4,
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
        }
    }
}

impl Model {
    pub fn draw(&mut self, shader: &mut Shader, camera: &Camera, proj_matrix: Matrix4<f32>) {
        shader.use_prog();
        self.transform_matrix.scale(0.01);
        // println!("Ah: {}", self.render_type);
        shader.set_matrix4("transform", self.transform_matrix.clone());
        shader.set_matrix4("view", camera.view.clone());
        shader.set_matrix4("projection", proj_matrix);
        for mesh in &self.meshes {
            mesh.draw(self.render_type, shader, camera.pos.clone());
        }
    }
}
