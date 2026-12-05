use nalgebra_glm as glm;
use glow::{HasContext, NativeUniformLocation};
use std::sync::Arc;

pub trait Uniform {
    unsafe fn write(&self, gl: Arc<glow::Context>, loc: Option<&NativeUniformLocation>);
}

impl Uniform for f32 {
    unsafe fn write(&self, gl: Arc<glow::Context>, loc: Option<&NativeUniformLocation>) {
        unsafe {
            gl.uniform_1_f32(loc, *self);
        }
    }
}

impl Uniform for i32 {
    unsafe fn write(&self, gl: Arc<glow::Context>, loc: Option<&NativeUniformLocation>) {
        unsafe {
            gl.uniform_1_i32(loc, *self);
        }
    }
}

impl Uniform for glm::Mat4 {
    unsafe fn write(&self, gl: Arc<glow::Context>, loc: Option<&NativeUniformLocation>) {
        unsafe {
            gl.uniform_matrix_4_f32_slice(loc, false, self.as_slice());
        }
    }
}

impl Uniform for glm::Vec3 {
    unsafe fn write(&self, gl: Arc<glow::Context>, loc: Option<&NativeUniformLocation>) {
        unsafe {
            gl.uniform_3_f32_slice(loc, self.as_slice());
        }
    }
}

impl Uniform for glm::Vec2 {
    unsafe fn write(&self, gl: Arc<glow::Context>, loc: Option<&NativeUniformLocation>) {
        unsafe {
            gl.uniform_2_f32_slice(loc, self.as_slice());
        }
    }
}
