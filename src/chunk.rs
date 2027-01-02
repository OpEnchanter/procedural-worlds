use std::sync::Arc;

use fastnoise_lite::FastNoiseLite;
use nalgebra_glm::{Vec3, vec3};
use rand::RngExt;

use crate::polygoniser;

pub struct chunk {
    pub vertex: Vec<f32>,
    pub index: Vec<u16>,
    pub position: Vec3,
}

pub fn gen_chunk(chunk_offset: Vec3, noise: Arc<FastNoiseLite>, voxel_shape: [Vec3; 8]) -> chunk {
    let mut chunk_verts:  Vec<f32> = vec![];
    let mut chunk_indcs: Vec<u16> = vec![];

    for cy in 0..5 {
        for x in 0..=16{
            for y in 0..=16 {
                for z in 0..=16 {
                    let mut field: [f32; 8] = [0.0; 8];
                    let noise = noise.clone();

                    let chunk_offset_y = (cy as f32) * 32.0;

                    let fy = chunk_offset_y + (y as f32 * 2.0);

                    for i in 0..=7 {
                        let py = fy + voxel_shape[i].y;
                        let n2 = if py >= 64.0 {
                            ((noise.get_noise_2d(
                                (x as f32 * 2.0 + voxel_shape[i].x + chunk_offset.x) * 0.2,
                                (z as f32 * 2.0 + voxel_shape[i].z + chunk_offset.z) * 0.2,
                            ) + 1.0) / 2.0 * 50.0) +
                            ((noise.get_noise_2d(
                                (x as f32 * 2.0 + voxel_shape[i].x + chunk_offset.x) * 1.0,
                                (z as f32 * 2.0 + voxel_shape[i].z + chunk_offset.z) * 1.0,
                            ) + 1.0) / 2.0 * 20.0) +
                            ((noise.get_noise_2d(
                                (x as f32 * 2.0 + voxel_shape[i].x + chunk_offset.x) * 10.0,
                                (z as f32 * 2.0 + voxel_shape[i].z + chunk_offset.z) * 10.0,
                            ) + 1.0) ) +
                            64.0
                        } else { 64.0 };

                        let n = if n2 > py {
                            ((
                            noise.get_noise_3d(
                                (x as f32 * 2.0 + voxel_shape[i].x + chunk_offset.x) * 0.5,
                                (y as f32 * 2.0 + voxel_shape[i].y + chunk_offset_y) * 0.5,
                                (z as f32 * 2.0 + voxel_shape[i].z + chunk_offset.z) * 0.5,
                            ) * 2.0 +
                            noise.get_noise_3d(
                                (x as f32 * 2.0 + voxel_shape[i].x + chunk_offset.x) * 2.0,
                                (y as f32 * 2.0 + voxel_shape[i].y + chunk_offset_y) * 2.0,
                                (z as f32 * 2.0 + voxel_shape[i].z + chunk_offset.z) * 2.0,
                            ) * 2.0 +
                            noise.get_noise_3d(
                                (x as f32 * 2.0 + voxel_shape[i].x + chunk_offset.x) * 2.0,
                                (y as f32 * 2.0 + voxel_shape[i].y + chunk_offset_y) * 2.0,
                                (z as f32 * 2.0 + voxel_shape[i].z + chunk_offset.z) * 2.0,
                            ) * 2.0
                            ) * 8.0).round() / 8.0
                        } else { 0.0 };
                        field[i] = (py - n2).clamp(-1.0, 1.0) + n;
                    }

                    if !(field.iter().all(|f| *f < 0.0) || field.iter().all(|f| *f > 0.0)) {
                        // Generate facet color
                        let mut facet_brightness: f32 = rand::rng().random();
                        facet_brightness = facet_brightness * 0.15 + 0.85;

                        let base_color = match fy {
                            x if x > 88.0 => { vec3(0.1, 0.6, 0.3) }
                            x if x > 64.0 => { vec3(0.29, 0.16, 0.062) }
                            x if x > -100.0 => { vec3(0.5, 0.5, 0.55) }
                            _ => { vec3(1.0, 0.3, 0.6) }
                        };

                        let facet_color = vec3(base_color.x * facet_brightness, base_color.y * facet_brightness, base_color.z * facet_brightness);

                        let mut mesh = polygoniser::polygonise(field, voxel_shape, 0.0);

                        for v in &mut mesh.vertices {
                            v.position.x += x as f32 * 2.0;
                            v.position.y += y as f32 * 2.0 + chunk_offset_y;
                            v.position.z += z as f32 * 2.0;
                        }

                        // Format the raw vertex data into a flat array with repeating syntax
                        // position (x,y,z), normal (x,y,z), texture coord (x,y)
                        let mut vertices_flat: Vec<f32> = mesh.vertices.iter().flat_map(|f| [
                            f.position.x,     f.position.y,     f.position.z,       // Position
                            f.normal.x,       f.normal.y,       f.normal.z,         // Normal
                            facet_color.x,    facet_color.y,    facet_color.z,      // Color
                            0.0,          0.0,                                      // Texture Coordinate
                            1.0                                                     // Light level
                        ]).collect();

                        for v in &mut mesh.indices {
                            *v += (chunk_verts.len() / 12) as u16;
                        }

                        chunk_verts.append(&mut vertices_flat);
                        chunk_indcs.append(&mut mesh.indices.clone());
                    }
                }
            }
        }
    }

    chunk {
        vertex: chunk_verts,
        index: chunk_indcs,
        position: chunk_offset
    }
}
