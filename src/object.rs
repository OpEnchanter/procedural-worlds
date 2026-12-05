use std::{fs::File, io::BufReader};

use nalgebra_glm as glm;
use obj::{Obj, TexturedVertex, load_obj};
use std::sync::Arc;
use glow::HasContext;

use crate::shader::Shader;

// Objects
pub struct Object {
    pub vao: glow::VertexArray,
    pub vbo: glow::Buffer,
    pub ebo: glow::Buffer,

    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,

    pub shader: Arc<Shader>,

    pub model: glm::Mat4,

    position: glm::Vec3,
    rotation: glm::Vec3,
}

impl Object {
    pub fn new(path: &str, gl: Arc<glow::Context>, shader: Arc<Shader>, position: glm::Vec3, rotation: glm::Vec3) -> Result<Self, String> {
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

        Ok(Self { vao, vbo, ebo, vertices, indices, shader, model, position, rotation })
    }
}
