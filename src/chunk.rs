use std::sync::Arc;

use fastnoise_lite::FastNoiseLite;
use nalgebra_glm::Vec3;

use crate::polygoniser;
use crate::object::{Object, ObjectBuilder};

pub fn gen_chunk(chunk_offset: Vec3, noise: Arc<FastNoiseLite>, voxel_shape: [Vec3; 8], gl: Arc<glow::Context>) -> Object {
    let mut chunk_verts: Vec<f32> = vec![];
    let mut chunk_indcs: Vec<u16> = vec![];

    for x in 0..=16{
        for y in 0..=16 {
            for z in 0..=16 {
                let mut field: [f32; 8] = [0.0; 8];
                for i in 0..=7 {
                    let n = (noise.get_noise_2d(
                        (x as f32 * 2.0 + voxel_shape[i].x + chunk_offset.x) * 10.0,
                        (z as f32 * 2.0 + voxel_shape[i].z + chunk_offset.z) * 10.0,
                    ) + 1.0) * 5.0;
                    field[i] = (y as f32 * 2.0 + voxel_shape[i].y + chunk_offset.y) - n;
                }

                let mut in_v = field.clone().to_vec();
                in_v.retain(|f| *f < 0.0);

                let mut out_v = field.clone().to_vec();
                out_v.retain(|f| *f > 0.0);

                if !(out_v.len() == 0 || in_v.len() == 0) {
                    let mut mesh = polygoniser::polygonise(field, voxel_shape, 0.0);

                    for v in &mut mesh.vertices {
                        v.position.x += x as f32 * 2.0;
                        v.position.y += y as f32 * 2.0;
                        v.position.z += z as f32 * 2.0;
                    }

                    // Format the raw vertex data into a flat array with repeating syntax
                    // position (x,y,z), normal (x,y,z), texture coord (x,y)
                    let mut vertices_flat: Vec<f32> = mesh.vertices.iter().flat_map(|f| [
                        f.position.x, f.position.y, f.position.z,   // Position
                        f.normal.x,   f.normal.y,   f.normal.z,     // Normal
                        0.0, 0.0                                    // Texture Coordinate
                    ]).collect();

                    for v in &mut mesh.indices {
                        *v += chunk_verts.len() as u16 / 8;
                    }

                    chunk_verts.append(&mut vertices_flat);
                    chunk_indcs.append(&mut mesh.indices.clone())
                }
            }
        }
    }

    ObjectBuilder::new(gl)
        .load_model(chunk_verts, chunk_indcs)
        .set_position(chunk_offset.x, chunk_offset.y, chunk_offset.z)
        .build()
}
