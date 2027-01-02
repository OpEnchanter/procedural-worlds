use std::{collections::HashMap, fs::File, io::BufReader, panic};

use nalgebra_glm::{self as glm, Vec3};
use obj::{Obj, TexturedVertex, load_obj};
use std::sync::Arc;
use glow::HasContext;

use crate::shader::Shader;

// Object builder
pub struct ObjectBuilder {
    vertices: Vec<f32>,
    indices: Vec<u16>,
    shader: Arc<Shader>,
    position: glm::Vec3,
    rotation: glm::Vec3,
    gl: Arc<glow::Context>
}
impl ObjectBuilder {
    pub fn new(gl: Arc<glow::Context>) -> Self {
        // Initialize object default shader
        let shader = Arc::new(Shader::new("src/shader/vertex.glsl", "src/shader/fragment.glsl", gl.clone()).unwrap_or_else(|e| panic!("Shader init failed {e}")));

        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
            shader,
            position: Vec3::new(0.0,0.0,0.0),
            rotation: Vec3::new(0.0,0.0,0.0),
            gl: gl.clone()
        }
    }

    pub fn load_model(mut self, vertices: Vec<f32>, indices: Vec<u16>) -> Self {
        self.vertices = vertices;
        self.indices = indices;
        self
    }

    pub fn load_model_obj(mut self, path: &str) -> Self {
        let input = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("File failed to open; {e}")));
        let obj: Obj<TexturedVertex> = load_obj(input).unwrap_or_else(|e| panic!("OBJ failed to read; {e}"));

        let vertices: Vec<f32> = obj.vertices
            .iter()
            .flat_map(|v| [
                v.position[0], v.position[1], v.position[2],
                v.normal[0],   v.normal[1],   v.normal[2],
                1.0, 0.0, 0.0,
                v.texture[0],  v.texture[1],
                0.0
            ])
            .collect();

        let indices: Vec<u16> = obj.indices;

        self.vertices = vertices;
        self.indices = indices;
        self
    }

    pub fn set_shader(mut self, shader: Arc<Shader>) -> Self {
        self.shader = shader;
        self
    }

    pub fn set_position(mut self, x: f32, y: f32, z: f32) -> Self {
        self.position.x = x;
        self.position.y = y;
        self.position.z = z;
        self
    }

    pub fn set_rotation(mut self, x: f32, y: f32, z: f32) -> Self {
        self.rotation.x = x;
        self.rotation.y = y;
        self.rotation.z = z;
        self
    }

    pub fn build(self) -> Object {
        Object::new(
            self.vertices,
            self.indices,
            self.gl.clone(),
            self.shader,
            self.position,
            self.rotation
        ).unwrap_or_else(|e| panic!("Object failed to initialize; {e}"))
    }
}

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
    pub fn new(vertices: Vec<f32>, indices: Vec<u16>, gl: Arc<glow::Context>, shader: Arc<Shader>, position: glm::Vec3, rotation: glm::Vec3) -> Result<Self, String> {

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

            // Identify indices of data as vertex, normal, color and texture coord
            gl.vertex_attrib_pointer_f32(
                0, // Vertex
                3,
                glow::FLOAT,
                false,
                12 * std::mem::size_of::<f32>() as i32,
                0
            );
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(
                1, // Normal
                3,
                glow::FLOAT,
                false,
                12 * std::mem::size_of::<f32>() as i32,
                3 * std::mem::size_of::<f32>() as i32
            );
            gl.enable_vertex_attrib_array(1);
            gl.vertex_attrib_pointer_f32(
                2, // Color
                3,
                glow::FLOAT,
                false,
                12 * std::mem::size_of::<f32>() as i32,
                6 * std::mem::size_of::<f32>() as i32
            );
            gl.enable_vertex_attrib_array(2);
            gl.vertex_attrib_pointer_f32(
                3, // Texture
                2,
                glow::FLOAT,
                false,
                12 * std::mem::size_of::<f32>() as i32,
                9 * std::mem::size_of::<f32>() as i32
            );
            gl.enable_vertex_attrib_array(3);
            gl.vertex_attrib_pointer_f32(
                4, // Light level
                1,
                glow::FLOAT,
                false,
                12 * std::mem::size_of::<f32>() as i32,
                11 * std::mem::size_of::<f32>() as i32
            );
            gl.enable_vertex_attrib_array(4);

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
