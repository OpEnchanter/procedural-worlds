use nalgebra_glm as glm;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use std::time::Duration;
use glow::HasContext;

use std::fs::File;
use std::io::BufReader;
use obj::{load_obj, Obj};

fn main() -> Result<(), String> {
    println!("Hello, world!");

    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;

    let window = video_subsystem
        .window("binbow", 800, 600)
        .opengl()
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let _gl_context = window.gl_create_context()?;
    window.gl_make_current(&_gl_context)?;

    let gl = unsafe {
        glow::Context::from_loader_function(|s| {
            video_subsystem.gl_get_proc_address(s) as *const _
        }) 
    };

    unsafe {
        gl.viewport(0, 0, 800, 600);
        gl.enable(glow::DEPTH_TEST);
    }

    let input = BufReader::new(File::open("src/model/suzanne.obj").map_err(|e| e.to_string())?);
    let obj: Obj = load_obj(input).map_err(|e| e.to_string())?;

    let vertices: Vec<f32> = obj.vertices
        .iter()
        .flat_map(|v| [
            v.position[0], v.position[1], v.position[2],
            v.normal[0],   v.normal[1],   v.normal[2]
        ])
        .collect();

    println!("{:#?}", vertices);

    let indices: Vec<u16> = obj.indices;

    let vertex_shader_src = r#"
        #version 330 core
        layout (location = 0) in vec3 aPos;
        layout (location = 1) in vec3 aNormal;

        uniform mat4 view;
        uniform mat4 projection;
        uniform mat4 model;

        out vec3 fragNormal;

        void main() {
            gl_Position = projection * view * model * vec4(aPos, 1.0);
            vec4 v4Norm = model * vec4(aNormal, 1.0);
            fragNormal = normalize(vec3(v4Norm.x, v4Norm.y, v4Norm.z));
        }
    "#;

    let fragment_shader_src = r#"
        #version 330 core
        out vec4 FragColor;

        in vec3 fragNormal;

        void main() {
            vec3 N = fragNormal;
            vec3 L = normalize(vec3(0.0,0.0,1.0));

            float diffuse = max(0, dot(N, L));
            float ambient = 0.3;
            vec3 color = vec3(0.4, 0.9, 0.7) * min(1.0, ambient + diffuse);
            FragColor = vec4(color, 1.0);
        }
    "#;

    let (program, vao) = unsafe {
        let vs = gl.create_shader(glow::VERTEX_SHADER)?;
        gl.shader_source(vs, vertex_shader_src);
        gl.compile_shader(vs);
        if !gl.get_shader_compile_status(vs) {
            let log = gl.get_shader_info_log(vs);
            return Err(format!("Vert shader failed:\n{log}"))
        }

        let fs = gl.create_shader(glow::FRAGMENT_SHADER)?;
        gl.shader_source(fs, fragment_shader_src);
        gl.compile_shader(fs);
        if !gl.get_shader_compile_status(fs) {
            let log = gl.get_shader_info_log(fs);
            return Err(format!("Frag shader failed:\n{log}"))
        }

        let program = gl.create_program()?;
        gl.attach_shader(program, vs);
        gl.attach_shader(program, fs);
        gl.link_program(program);
        gl.delete_shader(vs);
        gl.delete_shader(fs);

        let vao = gl.create_vertex_array()?;
        let vbo = gl.create_buffer()?;
        let ebo = gl.create_buffer()?;

        gl.bind_vertex_array(Some(vao));

        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        let vertex_bytes = std::slice::from_raw_parts(
            vertices.as_ptr() as *const u8,
            vertices.len() * std::mem::size_of::<f32>()
        );
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, vertex_bytes, glow::STATIC_DRAW);

        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ebo));
        let index_bits = std::slice::from_raw_parts(
            indices.as_ptr() as *const u8,
            indices.len() * std::mem::size_of::<u16>()
        );
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, index_bits, glow::STATIC_DRAW);

        
        gl.vertex_attrib_pointer_f32(
            0, 
            3, 
            glow::FLOAT, 
            false, 
            6 * std::mem::size_of::<f32>() as i32, 
            0
        );
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(
            1, 
            3, 
            glow::FLOAT, 
            false, 
            6 * std::mem::size_of::<f32>() as i32,
            3 * std::mem::size_of::<f32>() as i32
        );
        gl.enable_vertex_attrib_array(1);

        gl.clear_color(0.1, 0.2, 0.7, 1.0);

        (program, vao)
    };


    let mut camera_pos = glm::vec3(0.0, 0.0, 5.0);
    let camera_target = glm::vec3(0.0, 0.0, 0.0);
    let up = glm::vec3(0.0, 1.0, 0.0);
    
    let mut view;
    let projection = glm::perspective(800.0/600.0 as f32, (90.0 / 180.0) * glm::pi::<f32>(), 0.1, 1000.0);

    let timer = sdl_context.timer()?;

    let mut event_pump = sdl_context.event_pump()?;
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

        unsafe {
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            gl.use_program(Some(program));
            gl.bind_vertex_array(Some(vao));

            let model = glm::rotate(&glm::identity(), (15.0 / 180.0) * glm::pi::<f32>(), &glm::vec3(0.0, 1.0, 0.0));

            camera_pos = glm::vec3((timer.ticks() as f32 * 0.001).cos() * 5.0, 0.0, (timer.ticks() as f32 * 0.001).sin() * 5.0);
            view = glm::look_at(&camera_pos, &camera_target, &up);

            let view_loc = gl.get_uniform_location(program, "view");
            gl.uniform_matrix_4_f32_slice(view_loc.as_ref(), false, view.as_slice());

            let projection_loc = gl.get_uniform_location(program, "projection");
            gl.uniform_matrix_4_f32_slice(projection_loc.as_ref(), false, projection.as_slice());

            let model_loc = gl.get_uniform_location(program, "model");
            gl.uniform_matrix_4_f32_slice(model_loc.as_ref(), false, model.as_slice());
            

            gl.draw_elements(glow::TRIANGLES, indices.len() as i32, glow::UNSIGNED_SHORT, 0);
        }

        window.gl_swap_window();
        std::thread::sleep(Duration::from_millis(16));
    }

    Ok(())
}
