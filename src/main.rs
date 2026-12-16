use glfw::Key;
use scop::graphics::camera::Camera;
use scop::graphics::light::Light;
use scop::graphics::mesh::toggle_texture_mode;
use scop::graphics::model::Model;
use scop::graphics::shaders::{Shader, load_shaders_from_file};
use scop::graphics::window::Window;
use scop::math::matrix::Matrix4;
use scop::math::vec3::Vec3;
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
    // let vec_obj_path: Vec<Path> = vec![Path::from(&arg)];
    let obj_path: &Path = Path::new(&arg);
    // Initialise window + openGL + shaders
    let mut window = Window::new(1920, 1080, "scop");
    window.init_gl();
    let shaders = load_shaders_from_file();

    // Create Obj from file + rendering
    match ObjFile::new(obj_path) {
        Ok(obj) => {
            let mut light = Light::new(shaders.get("light").unwrap().clone());
            light.change_light_color(RGB {
                red: 0.6,
                green: 0.6,
                blue: 0.6,
            });
            light.model.transform_matrix = light.model.transform_matrix.scale(0.1);
            println!(
                "Obj vertex : {}\nMtl files nb: {}",
                obj.vertex.len(),
                obj.mtl_files.len()
            );

            // let pos_offset = obj.get_middle_offset();
            let mut model = obj.model;
            let mut time = window.get_time();
            let mut camera: Camera = Camera::new(&window.proj_matrix);
            // println!("{:?}\n{:?}", model.transform_matrix, pos_offset);
            camera.move_cam(
                Vec3 {
                    x: 0.0,
                    y: 0.0,
                    z: model.bounding_box.z * 1.35,
                },
                Vec3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            );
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
                camera.input_check(&window.key_pressed, &window.joystick, window.delta_time);
                camera.update_camera_pos();
                if window.path_drop_in.len() != 0 {
                    if let Ok(new_obj) = ObjFile::new(window.path_drop_in.pop().unwrap().as_path())
                    {
                        model = new_obj.model;
                        camera.move_cam(
                            Vec3 {
                                x: 0.0,
                                y: 0.0,
                                z: model.bounding_box.z * 1.35,
                            },
                            Vec3 {
                                x: 0.0,
                                y: 0.0,
                                z: 1.0,
                            },
                        );
                    }
                }
                Window::clear_frame();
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
            // let err = "\x1b[31m".to_string() + error + "\x1b[m";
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
    if window.key_pressed.contains(&Key::N) {
        *render = shader_switch();
        window.key_pressed.remove(&Key::N);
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
            current_shader.set_vec3("light.ambient", light.ambient.rgb_to_array().as_slice());
            current_shader.set_vec3("light.diffuse", light.diffuse.rgb_to_array().as_slice());
            current_shader.set_vec3("light.specular", light.specular.rgb_to_array().as_slice());
            current_shader.set_vec3("light.position", light.pos.as_array().as_slice());
            light.draw(camera);
            model.draw(&mut current_shader, camera);
        }
    }
    if *render == Render::GrayShader {
        model.transform_matrix.rotate(0.0, window.delta_time, 0.0);

        model.draw(&mut shaders.get("classic").unwrap().clone(), camera);
    }
    if *render == Render::TextureShader {
        // if !toggle_texture_mode(false) {
        //     toggle_texture_mode(true);
        // }
        model.draw(&mut shaders.get("outline").unwrap().clone(), camera);
    }
}

fn shader_switch() -> Render {
    static mut INDEX: u8 = 0;
    unsafe {
        INDEX += 1;
        if INDEX > 2 {
            INDEX = 0
        };
        match INDEX {
            2 => Render::LightShader,
            1 => Render::TextureShader,
            _ => Render::GrayShader,
        }
    }
}
