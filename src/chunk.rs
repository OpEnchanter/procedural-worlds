use std::sync::Arc;

use fastnoise_lite::FastNoiseLite;
use nalgebra_glm::{Vec3, vec3};
use rand::RngExt;

use crate::polygoniser;

#[derive(Debug)]
pub struct chunk {
    pub vertex: Vec<f32>,
    pub index: Vec<u16>,
    pub position: Vec3,
}

pub fn gen_chunk(chunk_offset: Vec3, noise: Arc<FastNoiseLite>, voxel_shape: [Vec3; 8], chunk_size: [i16; 2]) -> chunk {
    let mut chunk_verts:  Vec<f32> = vec![];
    let mut chunk_indcs: Vec<u16> = vec![];

    let chunk_vertical_size = 8;

    let mut scalar: Vec<f32> = vec![];

    // Generate scalar field
    for x in 0..(chunk_size[0]+2) {
        let fx = x as f32 * 2.0 + chunk_offset.x;
        for z in 0..(chunk_size[1]+2) {
            let fz = z as f32 * 2.0 + chunk_offset.z;
            for y in 0..((16 * chunk_vertical_size)+2) {
                let fy = (16.0 * chunk_vertical_size as f32) - y as f32 * 2.0;

                let py = fy;
                let n2 = if py >= 64.0 {
                    ((noise.get_noise_2d(
                        (fx) * 0.2,
                        (fz) * 0.2,
                    ) + 1.0) / 2.0 * 50.0) +
                    ((noise.get_noise_2d(
                        (fx) * 1.0,
                        (fz) * 1.0,
                    ) + 1.0) / 2.0 * 20.0) +
                    ((noise.get_noise_2d(
                        (fx) * 10.0,
                        (fz) * 10.0,
                    ) + 1.0) ) +
                    64.0
                } else { 64.0 };

                let n = if n2 > py {
                    ((
                    noise.get_noise_3d(
                        (fx) * 0.5,
                        (fy) * 0.5,
                        (fz) * 0.5,
                    ) * 2.0 +
                    noise.get_noise_3d(
                        (fx) * 2.0,
                        (fy) * 2.0,
                        (fz) * 2.0,
                    ) * 2.0 +
                    noise.get_noise_3d(
                        (fx) * 2.0,
                        (fy) * 2.0,
                        (fz) * 2.0,
                    ) * 2.0
                    ) * 8.0).round() / 8.0
                } else { 0.0 };

                scalar.push(
                    (py - n2).clamp(-1.0, 1.0) + n
                );
            }
        }
    }

    // Generate facets and calculate lighting
    for x in 0..chunk_size[0] {
        for z in 0..chunk_size[1] {
            let mut sky_lights: [f32; 4] = [1.0; 4];
            for y in 0..16 * chunk_vertical_size {
                let y_step = 1;
                let z_step = ((16 * chunk_vertical_size)+2) as usize;
                let x_step = (((16 * chunk_vertical_size)+2) * (chunk_size[1] + 2)) as usize;

                let cube_index_offset = (y as usize * y_step) + (z as usize * z_step) + (x as usize * x_step);

                let field: [f32; 8] = [
                    scalar[cube_index_offset + y_step + z_step],
                    scalar[cube_index_offset + y_step + x_step + z_step],
                    scalar[cube_index_offset + y_step + x_step],
                    scalar[cube_index_offset + y_step],

                    scalar[cube_index_offset + z_step],
                    scalar[cube_index_offset + x_step + z_step],
                    scalar[cube_index_offset + x_step],
                    scalar[cube_index_offset],
                ];
                let noise = noise.clone();

                let fy = (16.0 * chunk_vertical_size as f32) - y as f32 * 2.0;
                let fx = x as f32 * 2.0 + chunk_offset.x;
                let fz = z as f32 * 2.0 + chunk_offset.z;

                if !(field.iter().all(|f| *f < 0.0) || field.iter().all(|f| *f > 0.0)) {
                    // Generate facet color
                    let mut facet_brightness: f32 = rand::rng().random();
                    facet_brightness = facet_brightness * 0.15 + 0.85;

                    let base_color = match fy {
                        x if x > 88.0 + (noise.get_noise_2d(fx, fz) * 5.0) => { vec3(0.1, 0.6, 0.3) }
                        x if x > 64.0 + (noise.get_noise_2d(fx, fz) * 5.0) => { vec3(0.29, 0.16, 0.062) }
                        x if x > -500.0 => { vec3(0.5, 0.5, 0.55) }
                        _ => { vec3(1.0, 0.3, 0.6) }
                    };

                    let facet_color = vec3(base_color.x * facet_brightness, base_color.y * facet_brightness, base_color.z * facet_brightness);

                    let mut mesh = polygoniser::polygonise(field, voxel_shape, 0.0);

                    for v in &mut mesh.vertices {
                        v.position.x += x as f32 * 2.0;
                        v.position.y += fy;
                        v.position.z += z as f32 * 2.0;
                    }

                    let mut light_level = 0.0;
                    for l in sky_lights {
                        light_level += l;
                    }
                    light_level /= 4.0;

                    // Format the raw vertex data into a flat array with repeating syntax
                    // position (x,y,z), normal (x,y,z), texture coord (x,y)
                    let mut vertices_flat: Vec<f32> = mesh.vertices.iter().flat_map(|f| [
                        f.position.x,     f.position.y,     f.position.z,       // Position
                        f.normal.x,       f.normal.y,       f.normal.z,         // Normal
                        facet_color.x,    facet_color.y,    facet_color.z,      // Color
                        0.0,          0.0,                                      // Texture Coordinate
                        light_level                                             // Light level
                    ]).collect();

                    for i in 0..3 {
                        if field[i] <= 0.0 || field[i+4] <= 0.0 {
                            sky_lights[i] = 0.0;
                        }
                    }

                    for v in &mut mesh.indices {
                        *v += (chunk_verts.len() / 12) as u16;
                    }

                    chunk_verts.append(&mut vertices_flat);
                    chunk_indcs.append(&mut mesh.indices.clone());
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
