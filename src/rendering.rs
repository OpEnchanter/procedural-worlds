use nalgebra_glm::{self as glm, vec3};
use std::fs::{ File, read_to_string };
use std::io::BufReader;
use obj::{load_obj, Obj, TexturedVertex};
use glow::{HasContext, NativeFramebuffer, NativeProgram, NativeTexture, PixelUnpackData};
use sdl2::video;
use std::sync::Arc;

use crate::shader::Shader;
use crate::object::Object;

// Renderer
pub struct Renderer {
    pub objects: Vec<Object>,

    pub gl: Arc<glow::Context>,
    _gl_context: video::GLContext,

    pub projection: glm::Mat4,
    pub light_projection: glm::Mat4,
    pub light_view: glm::Mat4,
    pub window: sdl2::video::Window,

    pub sdl_context: sdl2::Sdl,

    pub depth_map_fbo: NativeFramebuffer,
    pub depth_map: NativeTexture,

    pub shadow_map_size: [i32; 2],

    pub depth_shader: Arc<Shader>,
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

        let (depth_map_fbo, depth_map, shadow_map_size) = unsafe {
            let (wx, wy) = window.drawable_size();
            gl.viewport(0, 0, wx as i32, wy as i32);
            gl.clear_color(0.2, 0.5, 0.9, 1.0);

            let shadow_map_size: [i32; 2] = [2048, 2048];

            let depth_map_fbo = gl.create_framebuffer().map_err(|e| e.to_string())?;
            let depth_map = gl.create_texture().map_err(|e| e.to_string())?;
            gl.bind_texture(glow::TEXTURE_2D, Some(depth_map));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::DEPTH_COMPONENT as i32,
                            shadow_map_size[0], shadow_map_size[1], 0, glow::DEPTH_COMPONENT, glow::FLOAT, PixelUnpackData::Slice(None));
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::NEAREST as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::REPEAT as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::REPEAT as i32);

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(depth_map_fbo));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(depth_map), 0);
            gl.draw_buffer(glow::NONE);
            gl.read_buffer(glow::NONE);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);

            (depth_map_fbo, depth_map, shadow_map_size)
        };
        let projection = glm::perspective(
            (window_dimensions[0] as f32 / window_dimensions[1] as f32),
            (fov / 180.0) * glm::pi::<f32>(),
            near_clip, far_clip
        );

        let light_projection = glm::ortho(-10.0, 10.0, -10.0, 10.0, 1.0, 30.0);
        let mut light_view = glm::look_at(
            &glm::vec3(0.0, 0.0, 1.0),
            &glm::vec3(0.0, 0.0, 0.0),
            &glm::vec3(0.0, 1.0, 0.0)
        );

        let depth_shader = Arc::new(Shader::new("src/shader/depth_vertex.glsl", "src/shader/depth_fragment.glsl", gl.clone())?);

        Ok(Self { gl, objects: vec!{}, projection, window, sdl_context, _gl_context, depth_map_fbo, depth_map, shadow_map_size, light_projection, light_view, depth_shader })
    }

    fn render_pass(
        &self,
        view_matrix: glm::Mat4,
        min_shading: f32,
        max_shading: f32,
        cross_hatching: f32,
        color_shading: f32,
        camera_position: glm::Vec3,
        shader: Option<Arc<Shader>>,
        projection_matrix: glm::Mat4,
        light_yaw: f32,
        light_pitch: f32,
        shadow_feathering: i32
    ) {
        unsafe {
            // Loop through every object, uploading necesarry data and rendering
            for object in &self.objects {
                let cur_shader: Arc<Shader> = match &shader {
                    Some(n) => {
                        n.use_program();
                        Arc::clone(&n)
                    },
                    None => {
                        object.shader.use_program();
                        Arc::clone(&object.shader)
                    }
                };
                self.gl.bind_vertex_array(Some(object.vao));

                cur_shader.set_uniform("uCrossHatching", cross_hatching as f32);
                cur_shader.set_uniform("uColorShading", cross_hatching as f32);
                cur_shader.set_uniform("uMinShading", cross_hatching as f32);
                cur_shader.set_uniform("uMaxShading", cross_hatching as f32);

                let (w, h) = self.window.drawable_size();
                cur_shader.set_uniform("uWindowSize", glm::vec2(w as f32, h as f32));

                cur_shader.set_uniform("model", object.model);
                cur_shader.set_uniform("model", view_matrix);
                cur_shader.set_uniform("model", projection_matrix);

                cur_shader.set_uniform("uCameraPosition", camera_position);

                cur_shader.set_uniform("uLightDir", glm::vec3(light_pitch.cos() * light_yaw.cos(), light_pitch.sin(), light_pitch.cos() * light_yaw.sin()));

                cur_shader.set_uniform("lightSpaceMatrix", self.light_projection * self.light_view);

                cur_shader.set_uniform("shadowMap", 0);
                cur_shader.set_uniform("shadowFeathering", shadow_feathering);

                // Draw object
                self.gl.draw_elements(glow::TRIANGLES, object.indices.len() as i32, glow::UNSIGNED_SHORT, 0);
            }
        }
    }

    pub fn render(
        &mut self,
        view_matrix: glm::Mat4,
        min_shading: f32,
        max_shading: f32,
        cross_hatching: f32,
        color_shading: f32,
        camera_position: glm::Vec3,
        light_yaw: f32,
        light_pitch: f32,
        shadow_feathering: i32
    ) {
        unsafe {
            self.light_view = glm::look_at(
                &(glm::vec3(light_pitch.cos() * light_yaw.cos(), light_pitch.sin(), light_pitch.cos() * light_yaw.sin()) * 10.0),
                &glm::vec3(0.0, 0.0, 0.0),
                &glm::vec3(0.0, 1.0, 0.0)
            );
            self.gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            self.gl.enable(glow::DEPTH_TEST);
            self.gl.enable(glow::CULL_FACE);

            self.gl.viewport(0, 0, self.shadow_map_size[0], self.shadow_map_size[1]);

            self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.depth_map_fbo));
            self.gl.clear(glow::DEPTH_BUFFER_BIT);
            self.gl.cull_face(glow::BACK);
            self.render_pass(
                view_matrix,
                min_shading,
                max_shading,
                cross_hatching,
                color_shading,
                camera_position,
                Some(self.depth_shader.clone()),
                self.light_projection,
                light_yaw,
                light_pitch,
                shadow_feathering
            );

            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            let (wx, wy) = self.window.drawable_size();
            self.gl.viewport(0, 0, wx as i32, wy as i32);
            self.gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.depth_map));
            self.gl.cull_face(glow::BACK);
            self.render_pass(
                view_matrix,
                min_shading,
                max_shading,
                cross_hatching,
                color_shading,
                camera_position,
                None,
                self.projection,
                light_yaw,
                light_pitch,
                shadow_feathering
            );
        }
    }

    pub fn add_object(&mut self, object: Object) {
        self.objects.push(object);
    }
}
