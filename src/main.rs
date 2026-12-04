use nalgebra_glm as glm;
use sdl2::event::Event;
use sdl2::keyboard::{Keycode, Scancode};
use std::time::{Duration, Instant};
use glow::HasContext;

use egui_sdl2::{egui, sdl2, EguiGlow};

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
    let mut camera_target = glm::vec3(0.0, 0.0, -1.0);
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

    renderer.add_object(rendering::Object::new(
        "src/model/floor.obj", 
        &renderer.gl, 
        program, 
        glm::vec3(0.0, -1.0, 0.0),
        glm::vec3(0.0, 0.0, 0.0)
    )?);

    // GUI
    let mut egui = EguiGlow::new(&renderer.window, renderer.gl.clone(), None, true);

    let mut mouse_captured = true;

    let mut min_shading = 2.0;
    let mut max_shading = 9.5;

    let bg_color: [f32; 3] = [0.1, 0.2, 0.3];

    let mut cross_hatching_influence: f32 = 1.0;
    let mut color_shading_influence: f32 = 0.1;

    let mut start = Instant::now();
    let mut fps_start = Instant::now();
    let mut frames = 0;
    let mut fps = 0;
    let mut deltatime: f32 = 0.0;

    let mut fps_target = 60;

    let mut frame_start = Instant::now();

    let mut light_yaw: f32 = 0.0;
    let mut light_pitch: f32 = 0.0;

    let mut shadow_feathering: i32 = 1;

    'running: loop {
        frame_start = Instant::now();

        let camera_right = glm::cross(&camera_target, &up);

        for event in event_pump.poll_iter() {
            if !mouse_captured { egui.on_event(&renderer.window, &event); }
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {mouse_captured = !mouse_captured; renderer.sdl_context.mouse().set_relative_mouse_mode(mouse_captured);},
                Event::MouseMotion { xrel, yrel, .. } => {
                    if mouse_captured {
                        camera_target = glm::rotate_vec3(&camera_target, (-xrel as f32) / 180.0, &glm::vec3(0.0, 1.0, 0.0));
                        camera_target = glm::rotate_vec3(&camera_target, (-yrel as f32) / 180.0, &camera_right);
                        camera_target = glm::normalize(&camera_target);
                    }
                }
                _ => {}
            }
        }

        let keys = event_pump.keyboard_state();

        let movement_speed = if keys.is_scancode_pressed(Scancode::LShift) { 0.05 } else { 0.01 };

        if keys.is_scancode_pressed(Scancode::W) { camera_pos += camera_target * movement_speed * deltatime }
        if keys.is_scancode_pressed(Scancode::S) { camera_pos -= camera_target * movement_speed * deltatime }

        if keys.is_scancode_pressed(Scancode::D) { camera_pos += camera_right * movement_speed * deltatime }
        if keys.is_scancode_pressed(Scancode::A) { camera_pos -= camera_right * movement_speed * deltatime }

        if keys.is_scancode_pressed(Scancode::Space) { camera_pos += up * movement_speed * deltatime }
        if keys.is_scancode_pressed(Scancode::LCtrl) { camera_pos -= up * movement_speed * deltatime }

        // Update view matrix
        view = glm::look_at(&camera_pos, &(camera_pos + camera_target), &up);

        renderer.render(
            view, 
            min_shading as f32, 
            max_shading as f32, 
            cross_hatching_influence as f32, 
            color_shading_influence as f32,
            camera_pos,
            light_yaw.to_radians(),
            light_pitch.to_radians(),
            shadow_feathering
        );

        egui.run(|ctx| {
            egui::Window::new("App Settings").show(ctx, |ui| {
                ui.add(egui::RangeSlider::new(&mut min_shading, &mut max_shading, 0.0..=35.0).text("shading"));
                ui.add(egui::Slider::new(&mut cross_hatching_influence, 0.0..=1.0).text("cross hatching"));
                ui.add(egui::Slider::new(&mut color_shading_influence, 0.0..=1.0).text("color shading"));
                ui.add(egui::Slider::new(&mut fps_target, 15..=1000).text("target fps"));
                ui.add(egui::Slider::new(&mut light_yaw, 0.0..=360.0).text("light yaw"));
                ui.add(egui::Slider::new(&mut light_pitch, 0.0..=360.0).text("light pitch"));
                ui.add(egui::Slider::new(&mut shadow_feathering, 0..=5).text("shadow feathering"));
                ui.label(format!("{} fps", fps));
            });
        });

        egui.paint();

        renderer.window.gl_swap_window();

        deltatime = start.elapsed().as_millis() as f32;
        start = Instant::now();

        frames += 1;

        if fps_start.elapsed().as_millis() >= 1000 {
            fps = frames;
            frames = 0;
            fps_start = Instant::now();
        }

        std::thread::sleep(Duration::from_millis((1000.0 - frame_start.elapsed().as_millis() as f32) as u64 / fps_target as u64));
    }

    Ok(())
}
