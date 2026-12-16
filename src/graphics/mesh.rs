use std::{mem, ptr};

use crate::graphics::camera::Camera;
use crate::graphics::gl_wrapper::{BufferObject, Vao, VertexAttribute};
use crate::graphics::shaders::Shader;
use crate::graphics::texture::Texture;
use crate::math::matrix::Matrix4;
use crate::math::vec3::Vec3;
use crate::parsers::mtl_parser::Material;
use gl::TRIANGLES;
use gl::types::{GLfloat, GLsizei};

pub type Normal = Vec3;
pub type TexCoord = (f32, f32);
pub type Face = Vec<FaceElem>;

#[derive(Debug, Clone)]
pub struct FaceElem {
    pub vertex: u32,
    pub tex_coord: Option<u32>,
    pub normals: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct Mesh {
    pub name: String,
    pub textures: Vec<Texture>,
    pub material: Material,
    pub indices: Vec<u32>,
    pub vertices: Vec<f32>,
    pub faces: Vec<Face>,
    pub smoothing: u8,
    pub transform_matrix: Matrix4<f32>,
    vao: Vao,
    vbo: BufferObject,
    ebo: BufferObject,
}

impl Default for Mesh {
    fn default() -> Self {
        Self {
            name: "Name undefined".to_string(),
            indices: vec![],
            vertices: vec![],
            textures: vec![],
            faces: vec![],
            smoothing: 0,
            material: Material::default(),
            vao: Vao::new(),
            vbo: BufferObject::new(gl::ARRAY_BUFFER, gl::STATIC_DRAW),
            ebo: BufferObject::new(gl::ELEMENT_ARRAY_BUFFER, gl::STATIC_DRAW),
            transform_matrix: Matrix4::identity(),
        }
    }
}

impl Mesh {
    pub fn new(name: String, texture: Vec<Texture>, smoothing: u8) -> Self {
        Self {
            name,
            indices: vec![],
            vertices: vec![],
            textures: texture,
            faces: vec![],
            smoothing,
            material: Material::default(),
            vao: Vao::new(),
            vbo: BufferObject::new(gl::ARRAY_BUFFER, gl::STATIC_DRAW),
            ebo: BufferObject::new(gl::ELEMENT_ARRAY_BUFFER, gl::STATIC_DRAW),
            transform_matrix: Matrix4::identity(),
        }
    }

    pub fn setup_mesh(&mut self) {
        if self.faces.is_empty() {
            return;
        }
        println!("setup mesh: {}", self.name);
        self.vao.bind();
        self.vbo.bind();
        self.vbo.store_f32_data(self.vertices.as_slice());
        self.ebo.bind();
        self.ebo.store_u32_data(self.indices.as_slice());

        let position_attribute = VertexAttribute::new(
            0,
            3,
            gl::FLOAT,
            gl::FALSE,
            9 * mem::size_of::<GLfloat>() as GLsizei,
            ptr::null(),
        );
        position_attribute.enable();

        let tex_attribute = VertexAttribute::new(
            1,
            2,
            gl::FLOAT,
            gl::FALSE,
            9 * mem::size_of::<GLfloat>() as GLsizei,
            (3 * mem::size_of::<GLfloat>()) as *const _,
        );
        tex_attribute.enable();

        let normal_attribute = VertexAttribute::new(
            2,
            3,
            gl::FLOAT,
            gl::FALSE,
            9 * mem::size_of::<GLfloat>() as GLsizei,
            (5 * mem::size_of::<GLfloat>()) as *const _,
        );
        normal_attribute.enable();

        let color_attribute = VertexAttribute::new(
            3,
            1,
            gl::FLOAT,
            gl::FALSE,
            9 * mem::size_of::<GLfloat>() as GLsizei,
            (8 * mem::size_of::<GLfloat>()) as *const _,
        );
        color_attribute.enable();

        self.vao.unbind();
    }

    pub fn draw(
        &mut self,
        render_type: u32,
        shader: &mut Shader,
        camera: &Camera,
        transform: Matrix4<f32>,
    ) {
        shader.use_prog();

        self.transform_matrix = self.transform_matrix.multiply(transform);
        shader.set_matrix4("view", camera.view.clone());
        shader.set_matrix4("projection", camera.proj_matrix.clone());
        shader.set_matrix4("transform", self.transform_matrix.clone());

        self.vao.bind();
        self.vbo.bind();

        shader.set_vec3(
            "material.diffuse",
            self.material.diffuse_color().rgb_to_array().as_slice(),
        );
        shader.set_vec3(
            "material.ambient",
            self.material.ambient_color().rgb_to_array().as_slice(),
        );
        shader.set_vec3(
            "material.specular",
            self.material.specular_color().rgb_to_array().as_slice(),
        );
        shader.set_float("material.d", self.material.d);
        shader.set_vec3("viewPos", &camera.transform.pos.as_array());
        if toggle_texture_mode(false) {
            shader.set_int("aTexMode", 1);
            if self.material.map_kd.id != 0 {
                self.material.map_kd.bind_2d_texture();
                shader.set_int("has_diffuseTexture", 1);
                shader.set_int("diffuseTexture", self.material.map_kd.id as i32);
            } else {
                shader.set_int("has_diffuseTexture", 0);
            }
            if self.material.map_pm.id != 0 {
                self.material.map_pm.bind_2d_texture();
                shader.set_int("has_metalness_text", 1);
                shader.set_int("metalnessTexture", self.material.map_pm.id as i32);
            } else {
                shader.set_int("has_metallicTexture", 0);
            }
            if self.material.map_ka.id != 0 {
                self.material.map_ka.bind_2d_texture();
                shader.set_int("has_ambientTexture", 1);
                shader.set_int("ambientTexture", self.material.map_ka.id as i32);
            } else {
                shader.set_int("has_ambientTexture", 0);
            }
            if self.material.map_d.id != 0 {
                self.material.map_d.bind_2d_texture();
                shader.set_int("has_alpha_tex", 1);
                shader.set_int("alphaTexture", self.material.map_d.id as i32);
            } else {
                shader.set_int("has_alpha_tex", 0);
            }
            if self.material.map_bump.id != 0 {
                self.material.map_bump.bind_2d_texture();
                shader.set_int("has_normal_tex", 1);
                shader.set_int("normalTexture", self.material.map_bump.id as i32);
            } else {
                shader.set_int("has_normal_tex", 0);
            }
        } else {
            shader.set_int("aTexMode", 0);
        }
        unsafe {
            gl::PolygonMode(gl::FRONT_AND_BACK, render_type);
            gl::DrawElements(
                TRIANGLES,
                self.indices.len() as GLsizei,
                gl::UNSIGNED_INT,
                ptr::null(),
            );
        }
        self.vbo.unbind();
        self.vao.unbind();
    }
}

///If ```toggle``` is false, function only return the current value without toggle it
pub fn toggle_texture_mode(toggle: bool) -> bool {
    static mut TEXTURE_MODE: bool = false;
    unsafe {
        if toggle {
            TEXTURE_MODE = !TEXTURE_MODE;
        }
        TEXTURE_MODE
    }
}
