use glfw::Key;
use scop::graphics::camera::Camera;
use scop::graphics::light::Light;
use scop::graphics::shaders::Shader;
use scop::graphics::window::Window;
use scop::math::vec3::Vec3;
use scop::parsers::mtl_parser::RGB;
use scop::parsers::obj_parser::ObjFile;
use std::collections::HashMap;
use std::env;
use std::path::Path;

extern crate glfw;

fn main() -> Result<(), String> {
    if env::args().size_hint().0 < 2 {
        return Err("Missing argument".to_string());
    }
    let arg = env::args().nth(1).unwrap_or_default();

    let mut window = Window::new(2880, 1800, "scop");
    window.init_gl();

    let mut shaders: HashMap<&str, Shader> = HashMap::new();
    shaders.insert(
        "light",
        Shader::new(
            "./src/graphics/shaders_files/light.vert",
            "./src/graphics/shaders_files/light.frag",
        ),
    );
    shaders.insert(
        "classic",
        Shader::new(
            "./src/graphics/shaders_files/vertex.vert",
            "./src/graphics/shaders_files/fragment.frag",
        ),
    );
    shaders.insert(
        "outline",
        Shader::new(
            "./src/graphics/shaders_files/outline_test.vert",
            "./src/graphics/shaders_files/outline_test.frag",
        ),
    );

    let obj_path: &Path = Path::new(&arg);
    if let Some(obj) = ObjFile::new(obj_path) {
        let mut light = Light::new(shaders.get("light").unwrap().clone());
        light.change_light_color(RGB {
            red: 0.5,
            green: 0.3,
            blue: 0.3,
        });
        println!(
            "Obj vertex : {}\nMtl files nb: {}",
            obj.vertex.len(),
            obj.mtl_files.len()
        );

        let pos_offset = obj.get_middle_offset();
        let mut model = obj.model;
        let mut time = window.get_time();

        let mut camera: Camera = Camera::new(&mut window);
        println!("{:?}", &pos_offset);
        println!("{:?}", &model.transform_matrix);
        model
            .transform_matrix
            .translate(pos_offset.x, pos_offset.y, pos_offset.z);
        println!("{:?}", &model.transform_matrix);

        camera.set_pos(Vec3 {
            x: -pos_offset.x * 1.5,
            y: -pos_offset.y * 1.5,
            z: -pos_offset.z * 2.0,
        });
        println!("cam pos: {:?}", camera.pos);

        unsafe {
            gl::Enable(gl::DEPTH_TEST);
            gl::DepthFunc(gl::LESS);
            gl::Enable(gl::BLEND);
            gl::BlendFuncSeparate(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA, gl::ONE, gl::ZERO);
        }
        let mut delta_time;
        let mut last_frame = 0.0;
        let mut _index: usize = 0;

        while !window.should_close() {
            let current_frame: f32 = window.get_time() as f32;
            delta_time = current_frame - last_frame;
            last_frame = current_frame;
            camera.input_check(&window.keys_state, window.joystick.clone(), delta_time);
            camera.update_camera_pos();
            unsafe {
                gl::ClearColor(0.0, 0.01, 0.1, 1.0);
                gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
            }
            if *(window.keys_state.get(&Key::V).unwrap()) {
                shaders.get("light").unwrap().clone().use_prog();
                if let Some(light_shader) = shaders.get("light") {
                    light_shader
                        .clone()
                        .set_vec3("lightColor", light.color().rbg_to_array().as_slice());
                }
                shaders
                    .get("light")
                    .unwrap()
                    .clone()
                    .set_vec3("light.position", light.pos.as_array().as_slice());
                light.draw(&camera, window.proj_matrix.clone());
                model.draw(
                    &mut shaders.get("light").unwrap().clone(),
                    &camera,
                    window.proj_matrix.clone(),
                );
            }
            if *(window.keys_state.get(&Key::B).unwrap()) {
                model.transform_matrix.rotate(0.0, delta_time as f32, 0.0);
                model.draw(
                    &mut shaders.get("classic").unwrap().clone(),
                    &camera,
                    window.proj_matrix.clone(),
                );
            }
            if *(window.keys_state.get(&Key::N).unwrap()) {
                model.draw(
                    &mut shaders.get("outline").unwrap().clone(),
                    &camera,
                    window.proj_matrix.clone(),
                );
            }
            time = window.update_title(time);
            window.update();
        }
    }
    Ok(())
}
