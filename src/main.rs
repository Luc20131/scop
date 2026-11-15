use glfw::Key;
use scop::graphics::camera::Camera;
use scop::graphics::light::Light;
use scop::graphics::mesh::toggle_texture_mode;
use scop::graphics::model::Model;
use scop::graphics::shaders::{Shader, load_shaders_from_file};
use scop::graphics::window::Window;
use scop::parsers::mtl_parser::RGB;
use scop::parsers::obj_parser::ObjFile;
use scop::utils::enums::Render;
use std::collections::HashMap;
use std::env;
use std::path::Path;

extern crate glfw;

fn main() -> Result<(), String> {
    // ARGs Check
    if env::args().size_hint().0 < 2 {
        return Err("Missing argument".to_string());
    }
    let arg = env::args().nth(1).unwrap_or_default();
    let obj_path: &Path = Path::new(&arg);

    // Initialise window + openGL + shaders
    let mut window = Window::new(1920, 1080, "scop");
    window.init_gl();
    let shaders = load_shaders_from_file();

    // Create Obj form file + rendering
    match ObjFile::new(obj_path) {
        Ok(obj) => {
            let mut light = Light::new(shaders.get("light").unwrap().clone());
            light.change_light_color(RGB {
                red: 0.6,
                green: 0.6,
                blue: 0.6,
            });
            println!(
                "Obj vertex : {}\nMtl files nb: {}",
                obj.vertex.len(),
                obj.mtl_files.len()
            );

            // let pos_offset = obj.get_middle_offset();
            let mut model = obj.model;
            let mut time = window.get_time();
            let mut camera: Camera = Camera::new(&window.proj_matrix);

            unsafe {
                gl::Enable(gl::DEPTH_TEST);
                gl::DepthFunc(gl::LESS);
                gl::Enable(gl::BLEND);
                gl::BlendFuncSeparate(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA, gl::ONE, gl::ZERO);
            }
            let mut last_frame = 0.0;
            let mut _index: usize = 0;
            let mut render = Render::GrayShader;

            while !window.should_close() {
                let current_frame: f32 = window.get_time() as f32;
                window.delta_time = current_frame - last_frame;
                last_frame = current_frame;
                camera.input_check(
                    &window.key_pressed,
                    window.joystick.clone(),
                    window.delta_time,
                );
                camera.update_camera_pos();
                unsafe {
                    gl::ClearColor(0.0, 0.01, 0.1, 1.0);
                    gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
                }
                rendering(
                    &mut render,
                    &mut window,
                    &shaders,
                    &mut light,
                    &mut camera,
                    &mut model,
                );
                time = window.update_fps_title(time);
                window.update();
            }
        }
        Err(error) => {
            // eprintln!("Error:",);
            return Err(error.to_string());
        }
    };
    Ok(())
}

fn rendering(
    render: &mut Render,
    window: &mut Window,
    shaders: &HashMap<String, Shader>,
    light: &mut Light,
    camera: &mut Camera,
    model: &mut Model,
) {
    if window.key_pressed.contains(&Key::T) {
        toggle_texture_mode(true);
        window.key_pressed.remove(&Key::T);
    }
    if window.key_pressed.contains(&Key::V) {
        *render = Render::LightShader;
    }
    if window.key_pressed.contains(&Key::B) {
        *render = Render::GrayShader;
    }
    if window.key_pressed.contains(&Key::N) {
        *render = Render::TextureShader;
    }
    if window.key_pressed.contains(&Key::L) {
        model.render_type = gl::LINE;
    }
    if window.key_pressed.contains(&Key::O) {
        model.render_type = gl::FILL;
    }
    if window.key_pressed.contains(&Key::Num2) {
        light.pos.x += 1.0;
    }
    if window.key_pressed.contains(&Key::Num1) {
        light.pos.x -= 1.0;
    }
    if *render == Render::LightShader {
        if let Some(tmp_shader) = shaders.get("light") {
            let mut current_shader = tmp_shader.clone();
            current_shader.use_prog();
            current_shader.set_float("light.constant", 1.0);
            current_shader.set_float("light.linear", light.linear);
            current_shader.set_float("light.quadratic", light.quadratic);
            current_shader.set_vec3("light.ambient", light.ambient.rbg_to_array().as_slice());
            current_shader.set_vec3("light.diffuse", light.diffuse.rbg_to_array().as_slice());
            current_shader.set_vec3("light.specular", light.specular.rbg_to_array().as_slice());
            current_shader.set_vec3("light.color", light.color().rbg_to_array().as_slice());
            current_shader.set_vec3("light.position", light.pos.as_array().as_slice());
            // light.draw(camera);
            model.draw(&mut current_shader, camera);
        }
    }
    if *render == Render::GrayShader {
        model.transform_matrix.rotate(0.0, window.delta_time, 0.0);
        model.draw(&mut shaders.get("classic").unwrap().clone(), camera);
    }
    if *render == Render::TextureShader {
        model.draw(&mut shaders.get("outline").unwrap().clone(), camera);
    }
}
