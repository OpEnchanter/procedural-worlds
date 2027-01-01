use egui_sdl2::egui::epaint::color;
use nalgebra_glm::{self as glm, Vec3, vec2, vec3};
use sdl2::event::Event;
use sdl2::keyboard::{Keycode, Scancode};
use sdl2::render;
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use std::{thread, vec};

use egui_sdl2::{egui, sdl2, EguiGlow};

use std::sync::{Arc, mpsc};

use fastnoise_lite::{FastNoiseLite, NoiseType};

use crate::object::{Object, ObjectBuilder};
use crate::polygoniser::plane_data;
use crate::shader::Shader;
use crate::chunk::gen_chunk;

mod rendering;
mod shader;
mod uniform;
mod object;
mod polygoniser;
mod chunk;

fn main() -> Result<(), String> {
    println!("Hello, world!");

    let mut renderer = rendering::Renderer::new("Window", [800, 600], 90.0, 0.01, 1000.0)?;

    let shader = Arc::new(Shader::new("src/shader/vertex.glsl", "src/shader/fragment.glsl", renderer.gl.clone())?);

    // Create camera
    let mut camera_pos = glm::vec3(0.0, 0.0, 5.0);
    let mut camera_target = glm::vec3(0.0, 0.0, -1.0);
    let up = glm::vec3(0.0, 1.0, 0.0);

    // Define camera matrices
    let mut view;

    let mut event_pump = renderer.sdl_context.event_pump()?;

    // Make objects!
    for x in 0..0 {
        for y in 0..10 {
            renderer.add_object(
                ObjectBuilder::new(renderer.gl.clone())
                    .load_model_obj("src/model/smooth_ball.obj")
                    .set_position(x as f32 * 5.0, 0.0, y as f32 * 5.0)
                    .set_shader(shader.clone())
                    .build()
            );
        }
    }

    renderer.add_object(
        ObjectBuilder::new(renderer.gl.clone())
            .load_model_obj("src/model/smooth_ball.obj")
            .set_position(20.0, 0.0, 0.0)
            .set_shader(shader.clone())
            .build()
    );

    renderer.add_object(
        ObjectBuilder::new(renderer.gl.clone())
            .load_model_obj("src/model/smooth_ball.obj")
            .set_position(0.0, 0.0, 20.0)
            .set_shader(shader.clone())
            .build()
    );

    // Marching cubes objects
    let mut noise: Arc<FastNoiseLite> = Arc::new(FastNoiseLite::new());
    Arc::get_mut(&mut noise).unwrap_or_else(|| panic!("Noise failed to load.")).set_noise_type(Some(NoiseType::Perlin));

    let field_positions = [
        // Cube's bottom vertices
        vec3(-1.0, -1.0, 1.0),
        vec3(1.0, -1.0, 1.0),
        vec3(1.0, -1.0, -1.0),
        vec3(-1.0, -1.0, -1.0),


        // Top vertices
        vec3(-1.0, 1.0, 1.0),
        vec3(1.0, 1.0, 1.0),
        vec3(1.0, 1.0, -1.0),
        vec3(-1.0, 1.0, -1.0)
    ];

    let worldgen_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(10)
        .build()
        .unwrap_or_else(|f| panic!("Worldgen thread pool failed to initialize!\nErr:\n{f}"));

    let worldgen_size: [i32; 3] = [20, 5, 20];

    let (tx, rx) = mpsc::channel();

    for x in 0..worldgen_size[0] {
        for y in 0..worldgen_size[1] {
            for z in 0..worldgen_size[2] {
                let tx_clone = tx.clone();
                let noise_clone = noise.clone();
                worldgen_pool.spawn(move || {
                    let c = gen_chunk(vec3(x as f32*32.0, y as f32*32.0, z as f32*32.0), noise_clone.clone(), field_positions);
                    tx_clone.send(c).unwrap();
                });
            }
        }
    }


    let mut pending_chunks: VecDeque<chunk::chunk> = VecDeque::new();

    // GUI
    let mut egui = EguiGlow::new(&renderer.window, renderer.gl.clone(), None, true);

    let mut mouse_captured = true;

    let mut min_shading = 5.0;
    let mut max_shading = 20.0;

    let mut cross_hatching_influence: f32 = 0.0;
    let mut color_shading_influence: f32 = 1.0;

    let mut start = Instant::now();
    let mut fps_start = Instant::now();
    let mut frames = 0;
    let mut fps = 0;
    let mut deltatime: f32 = 0.0;

    let mut fps_target = 60;

    let mut frame_start: Instant;

    let mut light_yaw: f32 = 0.0;
    let mut light_pitch: f32 = 270.0;

    let mut shadow_feathering: i32 = 1;

    let mut sensitivity: f32 = 0.15;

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
                        camera_target = glm::rotate_vec3(&camera_target, (-xrel as f32) / 180.0 * sensitivity, &glm::vec3(0.0, 1.0, 0.0));
                        camera_target = glm::rotate_vec3(&camera_target, (-yrel as f32) / 180.0 * sensitivity, &camera_right);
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

        shader.use_program();
        shader.set_uniform("uCrossHatching", cross_hatching_influence as f32);
        shader.set_uniform("uColorShading", color_shading_influence as f32);
        shader.set_uniform("uMinShading", min_shading as f32);
        shader.set_uniform("uMaxShading", max_shading as f32);

        let ly = light_yaw.to_radians();
        let lp = light_pitch.to_radians();

        shader.set_uniform("uLightDir", glm::vec3(lp.cos() * ly.cos(), lp.sin(), lp.cos() * ly.sin()));

        shader.set_uniform("shadowMap", 0);
        shader.set_uniform("shadowFeathering", shadow_feathering);

        renderer.render(
            view,
            ly.to_radians(),
            lp.to_radians()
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
                ui.add(egui::Slider::new(&mut sensitivity, 0.0..=1.0).text("look sensitivity"));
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

        // Add any chunks that have finished being processed
        pending_chunks.extend(rx.try_iter());
        let n = pending_chunks.len().min(10);
        let queued: Vec<chunk::chunk> = pending_chunks.drain(..n).collect();
        for c in queued {
            renderer.add_object(
                ObjectBuilder::new(renderer.gl.clone())
                    .load_model(c.vertex, c.index)
                    .set_position(c.position.x, c.position.y, c.position.z)
                    .set_shader(shader.clone())
                    .build()
            );
        }

        //std::thread::sleep(Duration::from_millis((1000.0 - frame_start.elapsed().as_millis() as f32) as u64 / fps_target as u64));
    }

    Ok(())
}
