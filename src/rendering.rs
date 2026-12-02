use nalgebra_glm as glm;
use std::fs::File;
use std::io::BufReader;
use obj::{load_obj, Obj, TexturedVertex};
use glow::HasContext;
use sdl2::video;
use std::sync::Arc;

// Objects
pub struct Object {
    pub vao: glow::VertexArray,
    pub vbo: glow::Buffer,
    pub ebo: glow::Buffer,

    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,

    pub program: glow::Program,

    pub model: glm::Mat4,

    position: glm::Vec3,
    rotation: glm::Vec3,
}

impl Object {
    pub fn new(path: &str, gl: &glow::Context, shader_program: glow::Program, position: glm::Vec3, rotation: glm::Vec3) -> Result<Self, String> {
        let input = BufReader::new(File::open(path).map_err(|e| e.to_string())?);
        let obj: Obj<TexturedVertex> = load_obj(input).map_err(|e| e.to_string())?;

        let vertices: Vec<f32> = obj.vertices
            .iter()
            .flat_map(|v| [
                v.position[0], v.position[1], v.position[2],
                v.normal[0],   v.normal[1],   v.normal[2],
                v.texture[0],  v.texture[1]
            ])
            .collect();

        let indices: Vec<u16> = obj.indices;

        let (vao, vbo, ebo) = unsafe {
            // Create VAO, VBO, and EBO
            let vao = gl.create_vertex_array()?;
            let vbo = gl.create_buffer()?;
            let ebo = gl.create_buffer()?;

            // Bind VAO
            gl.bind_vertex_array(Some(vao));

            // Bind VBO Buffer
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            let vertex_bytes = std::slice::from_raw_parts(
                vertices.as_ptr() as *const u8,
                vertices.len() * std::mem::size_of::<f32>()
            );
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, vertex_bytes, glow::STATIC_DRAW);

            // Bind EBO Buffer
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ebo));
                let index_bits = std::slice::from_raw_parts(
                    indices.as_ptr() as *const u8,
                    indices.len() * std::mem::size_of::<u16>()
                );
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, index_bits, glow::STATIC_DRAW);

            // Identify indices of data as vertex and normal
            gl.vertex_attrib_pointer_f32(
                0, // Vertex
                3, 
                glow::FLOAT, 
                false, 
                8 * std::mem::size_of::<f32>() as i32, 
                0
            );
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(
                1, // Normal
                3, 
                glow::FLOAT, 
                false, 
                8 * std::mem::size_of::<f32>() as i32,
                3 * std::mem::size_of::<f32>() as i32
            );
            gl.enable_vertex_attrib_array(1);
            gl.vertex_attrib_pointer_f32(
                2, // Texture
                2, 
                glow::FLOAT, 
                false, 
                8 * std::mem::size_of::<f32>() as i32,
                6 * std::mem::size_of::<f32>() as i32
            );
            gl.enable_vertex_attrib_array(2);

            (vao, vbo, ebo)
        };

        let mut model = glm::identity();
        model = glm::translate(&model, &position);
        model = glm::rotate(&model, rotation.z.to_radians(), &glm::vec3(0.0, 0.0, 1.0));
        model = glm::rotate(&model, rotation.y.to_radians(), &glm::vec3(0.0, 1.0, 0.0));
        model = glm::rotate(&model, rotation.x.to_radians(), &glm::vec3(1.0, 0.0, 0.0));

        Ok(Self { vao, vbo, ebo, vertices, indices, program: shader_program, model, position, rotation })
    }
}

// Renderer
pub struct Renderer {
    pub objects: Vec<Object>,

    pub gl: Arc<glow::Context>,
    _gl_context: video::GLContext,

    pub projection: glm::Mat4,
    pub window: sdl2::video::Window,

    pub sdl_context: sdl2::Sdl,
}

impl Renderer {
    pub fn new(window_name: &str, window_dimensions: [u32; 2], fov: f32, near_clip: f32, far_clip: f32) -> Result<Self, String> {
        let sdl_context = sdl2::init()?; // Init SDL context
        let video_subsystem = sdl_context.video()?; // Init video subsystem

        // Init window
        let window = video_subsystem
            .window(window_name, window_dimensions[0], window_dimensions[1])
            .opengl()
            .position_centered()
            .build()
            .map_err(|e| e.to_string())?;

        let _gl_context = window.gl_create_context()?;
        window.gl_make_current(&_gl_context)?;

        sdl_context.mouse().set_relative_mouse_mode(true);

        let gl = unsafe {
            Arc::new(glow::Context::from_loader_function(|s| {
                video_subsystem.gl_get_proc_address(s) as *const _
            }))
        };

        unsafe {
            gl.viewport(0, 0, window_dimensions[0] as i32, window_dimensions[1] as i32);
            gl.clear_color(0.2, 0.5, 0.9, 1.0);
        };
        let projection = glm::perspective(
            (window_dimensions[0] as f32 / window_dimensions[1] as f32), 
            (fov / 180.0) * glm::pi::<f32>(), 
            near_clip, far_clip
        );

        Ok(Self { gl, objects: vec!{}, projection, window, sdl_context, _gl_context })
    }

    pub fn render(
        &self, 
        view_matrix: glm::Mat4, 
        min_shading: f32, 
        max_shading: f32, 
        cross_hatching: f32,
        color_shading: f32
    ) {
        unsafe {
            self.gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            self.gl.enable(glow::DEPTH_TEST);
            self.gl.enable(glow::CULL_FACE);

            // Loop through every object, uploading necesarry data and rendering
            for object in &self.objects {
                self.gl.use_program(Some(object.program));
                self.gl.bind_vertex_array(Some(object.vao));

                let cross_hatching_loc = self.gl.get_uniform_location(object.program, "uCrossHatching");
                self.gl.uniform_1_f32(cross_hatching_loc.as_ref(), cross_hatching as f32);

                let color_shading_loc = self.gl.get_uniform_location(object.program, "uColorShading");
                self.gl.uniform_1_f32(color_shading_loc.as_ref(), color_shading as f32);

                let min_shading_loc = self.gl.get_uniform_location(object.program, "uMinShading");
                self.gl.uniform_1_f32(min_shading_loc.as_ref(), min_shading as f32);

                let max_shading_loc = self.gl.get_uniform_location(object.program, "uMaxShading");
                self.gl.uniform_1_f32(max_shading_loc.as_ref(), max_shading as f32);
                
                // Upload window size
                let win_size_loc = self.gl.get_uniform_location(object.program, "uWindowSize");
                let (w, h) = self.window.drawable_size();
                self.gl.uniform_2_f32(win_size_loc.as_ref(), w as f32, h as f32);

                // Upload model matrix to shader
                let model_loc = self.gl.get_uniform_location(object.program, "model");
                self.gl.uniform_matrix_4_f32_slice(model_loc.as_ref(), false, object.model.as_slice());

                // Upload view matrix to shader
                let view_loc = self.gl.get_uniform_location(object.program, "view");
                self.gl.uniform_matrix_4_f32_slice(view_loc.as_ref(), false, view_matrix.as_slice());

                // Upload projection matrix to shader
                let projection_loc = self.gl.get_uniform_location(object.program, "projection");
                self.gl.uniform_matrix_4_f32_slice(projection_loc.as_ref(), false, self.projection.as_slice());
                
                // Draw object
                self.gl.draw_elements(glow::TRIANGLES, object.indices.len() as i32, glow::UNSIGNED_SHORT, 0);
            }
        }
    }

    pub fn add_object(&mut self, object: Object) {
        self.objects.push(object);
    }
}