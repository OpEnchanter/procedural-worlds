use nalgebra_glm as glm;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use std::time::Duration;
use glow::HasContext;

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
    let camera_target = glm::vec3(0.0, 0.0, 0.0);
    let up = glm::vec3(0.0, 1.0, 0.0);
    
    // Define camera matrices
    let mut view;
    let projection = glm::perspective(800.0/600.0 as f32, (90.0 / 180.0) * glm::pi::<f32>(), 0.1, 1000.0);

    let timer = renderer.sdl_context.timer()?;
    let mut event_pump = renderer.sdl_context.event_pump()?;

    // Make objects!
    let obj1 = rendering::Object::new(
        "src/model/suzanne.obj", 
        &renderer.gl, 
        program, 
        glm::vec3(1.0, 0.0, 0.0),
        glm::vec3(0.0, 0.0, 0.0)
    )?;
    renderer.add_object(obj1);

    let obj2 = rendering::Object::new(
        "src/model/cube.obj", 
        &renderer.gl, 
        program, 
        glm::vec3(-1.0, 0.0, 0.0),
        glm::vec3(0.0, 45.0, 15.0)
    )?;
    renderer.add_object(obj2);

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                _ => {}
            }
        }

        // Update view matrix
        camera_pos = glm::vec3((timer.ticks() as f32 * 0.001).cos() * 8.0, 0.0, (timer.ticks() as f32 * 0.001).sin() * 8.0);
        view = glm::look_at(&camera_pos, &camera_target, &up);

        renderer.render(view);

        std::thread::sleep(Duration::from_millis(16));
    }

    Ok(())
}
