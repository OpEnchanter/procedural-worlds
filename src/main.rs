use nalgebra_glm as glm;
use sdl2::event::Event;
use sdl2::keyboard::{Keycode, Scancode};
use std::time::Duration;
use glow::HasContext;

use imgui::Ui;

use std::fs;

mod rendering;

fn main() -> Result<(), String> {
    println!("Hello, world!");

    let mut renderer = rendering::Renderer::new("Window", [800, 600], 90.0, 0.01, 1000.0)?;

    let vertex_shader_src = fs::read_to_string("src/shader/vertex.glsl").map_err(|e| e.to_string())?;
    let fragment_shader_src = fs::read_to_string("src/shader/fragment.glsl").map_err(|e| e.to_string())?;

    let program = unsafe {
        let vs = renderer.gl.create_shader(glow::VERTEX_SHADER)?;
        renderer.gl.shader_source(vs, &vertex_shader_src);
        renderer.gl.compile_shader(vs);
        if !renderer.gl.get_shader_compile_status(vs) {
            let log = renderer.gl.get_shader_info_log(vs);
            return Err(format!("Vert shader failed:\n{log}"))
        }

        let fs = renderer.gl.create_shader(glow::FRAGMENT_SHADER)?;
        renderer.gl.shader_source(fs, &fragment_shader_src);
        renderer.gl.compile_shader(fs);
        if !renderer.gl.get_shader_compile_status(fs) {
            let log = renderer.gl.get_shader_info_log(fs);
            return Err(format!("Frag shader failed:\n{log}"))
        }

        let program = renderer.gl.create_program()?;
        renderer.gl.attach_shader(program, vs);
        renderer.gl.attach_shader(program, fs);
        renderer.gl.link_program(program);
        renderer.gl.delete_shader(vs);
        renderer.gl.delete_shader(fs);

        program
    };

    // Create camera
    let mut camera_pos = glm::vec3(0.0, 0.0, 5.0);
    let mut camera_target = glm::vec3(0.0, 0.0, 1.0);
    let up = glm::vec3(0.0, 1.0, 0.0);
    
    // Define camera matrices
    let mut view;

    let timer = renderer.sdl_context.timer()?;
    let mut event_pump = renderer.sdl_context.event_pump()?;

    // Make objects!
    renderer.add_object(rendering::Object::new(
        "src/model/smooth_ball.obj", 
        &renderer.gl, 
        program, 
        glm::vec3(0.0, 0.0, 0.0),
        glm::vec3(0.0, 0.0, 0.0)
    )?);

    renderer.add_object(rendering::Object::new(
        "src/model/cube.obj", 
        &renderer.gl, 
        program, 
        glm::vec3(-1.0, 0.0, 0.0),
        glm::vec3(0.0, 45.0, 15.0)
    )?);

    renderer.add_object(rendering::Object::new(
        "src/model/suzanne.obj", 
        &renderer.gl, 
        program, 
        glm::vec3(-5.0, -0.2, 1.0),
        glm::vec3(0.0, 45.0, 15.0)
    )?);

    // imgui
    let mut imgui = imgui::Context::create();

    'running: loop {
        let camera_right = glm::cross(&camera_target, &up);

        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::MouseMotion { xrel, yrel, .. } => {
                    camera_target = glm::rotate_vec3(&camera_target, (-xrel as f32) / 180.0, &glm::vec3(0.0, 1.0, 0.0));
                    camera_target = glm::rotate_vec3(&camera_target, (-yrel as f32) / 180.0, &camera_right);
                }
                _ => {}
            }
        }

        let keys = event_pump.keyboard_state();

        let movement_speed = if keys.is_scancode_pressed(Scancode::LShift) { 0.5 } else { 0.3 };

        if keys.is_scancode_pressed(Scancode::W) { camera_pos += camera_target * movement_speed }
        if keys.is_scancode_pressed(Scancode::S) { camera_pos -= camera_target * movement_speed }

        if keys.is_scancode_pressed(Scancode::D) { camera_pos += camera_right * movement_speed }
        if keys.is_scancode_pressed(Scancode::A) { camera_pos -= camera_right * movement_speed }

        if keys.is_scancode_pressed(Scancode::Space) { camera_pos += up * movement_speed }
        if keys.is_scancode_pressed(Scancode::LCtrl) { camera_pos -= up * movement_speed }

        // Update view matrix
        view = glm::look_at(&camera_pos, &(camera_pos + camera_target), &up);

        renderer.render(view);

        std::thread::sleep(Duration::from_millis(16));
    }

    Ok(())
}
