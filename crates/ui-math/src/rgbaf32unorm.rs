use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct Rgbaf32unorm {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgbaf32unorm {
    pub const WHITE: Self = Self{ r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
    pub const BLACK: Self = Self{ r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    pub const TRANSPARENT: Self = Self{ r: 0.0, g: 0.0, b: 0.0, a: 0.0 };

    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self {
            r,
            g,
            b,
            a
        }
    }

    pub fn from_hex(hex: u32) -> Self {
        let r8: u8 = ((hex >> 24) & 0xFF) as u8;
        let g8: u8 = ((hex >> 16) & 0xFF) as u8;
        let b8: u8 = ((hex >> 8) & 0xFF) as u8;
        let a8: u8 = (hex & 0xFF) as u8;

        Self {
            r: srgb_to_linear(r8),
            g: srgb_to_linear(g8),
            b: srgb_to_linear(b8),
            a: a8 as f32 / 255.0f32,
        }
    }
}

fn srgb_to_linear(component: u8) -> f32 {
    let curve_unorm = component as f32 / 255.0f32;
    let curve_linear: f32;

    if curve_unorm <= 0.04045 {
        curve_linear = curve_unorm / 12.92;
    } else {
        curve_linear = ((curve_unorm + 0.055) / 1.055).powf(2.4);
    }

    curve_linear
}
