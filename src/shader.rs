use std::{collections::HashMap, fs};

use std::sync::{Arc, Mutex};
use glow::{self, HasContext};

use crate::uniform;

pub struct Shader {
    pub program: glow::NativeProgram,
    pub gl: Arc<glow::Context>,

    uniform_cache: Mutex<HashMap<String, Option<glow::UniformLocation>>>
}

impl Shader {
    pub fn new(vs_path: &str, fs_path: &str, gl: Arc<glow::Context>) -> Result<Self, String> {

        let vs_src = fs::read_to_string(vs_path).map_err(|e| e.to_string())?;
        let fs_src = fs::read_to_string(fs_path).map_err(|e| e.to_string())?;

        let program: glow::NativeProgram = unsafe {
            let vs = gl.create_shader(glow::VERTEX_SHADER)?;
            gl.shader_source(vs, &vs_src);
            gl.compile_shader(vs);

            if !gl.get_shader_compile_status(vs) {
                let log = gl.get_shader_info_log(vs);
                return Err(format!("Vertex shader compilation failed:\n{}", log));
            }

            let fs = gl.create_shader(glow::FRAGMENT_SHADER)?;
            gl.shader_source(fs, &fs_src);
            gl.compile_shader(fs);

            if !gl.get_shader_compile_status(fs) {
                let log = gl.get_shader_info_log(fs);
                return Err(format!("Fragment shader compilation failed:\n{}", log));
            }

            let program = gl.create_program()?;
            gl.attach_shader(program, vs);
            gl.attach_shader(program, fs);
            gl.link_program(program);
            gl.delete_shader(vs);
            gl.delete_shader(fs);

            program
        };

        return Ok(Self { program, gl: gl.clone(), uniform_cache: Mutex::new(HashMap::new()) })
    }

    pub fn set_uniform(&self, name: &str, value: impl uniform::Uniform) {
        unsafe {
            let mut cache = self.uniform_cache.lock().unwrap();
            let uniform_loc = cache
                .entry(name.to_string())
                .or_insert_with(||
                    self.gl.get_uniform_location(self.program, &name)
                );
            value.write(self.gl.clone(), uniform_loc.as_ref());
        }
    }

    pub fn use_program(&self) {
        unsafe {
            self.gl.use_program(Some(self.program));
        }
    }
}
