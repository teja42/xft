use glam::Mat4;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct Transform2D {
    pub mat: Mat4,
}

impl Transform2D {
    pub const IDENTITY: Mat4 = Mat4::IDENTITY;

    pub fn new(mat: Mat4) -> Self {
        Self{ mat }
    }

    pub fn ortho(scaled_width: f32, scaled_height: f32) -> Self {
        Self {
            mat: Mat4::orthographic_rh(
                0.0,
                scaled_width,
                scaled_height,
                0.0,
                -1.0,
                1.0,
            )
        }
    }

    pub fn then(&self, rhs: &Self) -> Self {
        Self { mat: rhs.mat * self.mat }
    }
}
