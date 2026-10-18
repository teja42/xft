use std::slice::{Iter, IterMut};

use ui_math::{Corner, Edge, Point, Rgbaf32unorm, ScaledPixel};

#[derive(Copy, Clone, Debug)]
pub struct SceneRectOuline {
    pub color: Rgbaf32unorm,
    pub size: ScaledPixel,
}

#[derive(Copy, Clone, Debug)]
pub struct SceneRectBorder {
    pub size: Edge<ScaledPixel>,
    pub color: Edge<Rgbaf32unorm>,
}

impl SceneRectOuline {
    pub fn zero() -> Self {
        Self {
            color: Rgbaf32unorm::TRANSPARENT,
            size: ScaledPixel(0.0),
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct SceneRect {
    pub origin: Point<ScaledPixel>,
    pub width: ScaledPixel,
    pub height: ScaledPixel,
    pub color: Rgbaf32unorm,
    pub radii: Corner<ScaledPixel>,
    pub outline: Option<SceneRectOuline>,
    pub border: Option<SceneRectBorder>,
}

impl SceneRect {
    pub fn get_clamped_radii(&self) -> [f32; 4] {
        let mut radii: [f32; 4] = [
            self.radii.top_left.0,
            self.radii.top_right.0,
            self.radii.bottom_right.0,
            self.radii.bottom_left.0,
        ];

        // TODO: use logical pixels here. On this device scale factor = 1 so it looks fine for now
        let max_border_size = f32::min(self.width.0 / 2.0, self.height.0 / 2.0);

        // TODO: instead of only allowing per-corner radius to be less than or equal to max_border_size.
        // Allow (top_left + bottom_left <= max_border_size) AND (top_right + bottom_right <= max_border_size).
        // Requires a change to sdf math.
        radii[0] = f32::min(radii[0], max_border_size);
        radii[3] = f32::min(radii[3], max_border_size);
        radii[1] = f32::min(radii[1], max_border_size);
        radii[2] = f32::min(radii[2], max_border_size);

        radii
    }
}

pub struct Scene {
    rects: Vec<SceneRect>,
}

const DEFAULT_RECT_LIST_CAPACITY: usize = 5_000;

impl Scene {
    pub fn new() -> Self {
        Self {
            rects: Vec::with_capacity(DEFAULT_RECT_LIST_CAPACITY),
        }
    }

    pub fn clear(&mut self) {
        self.rects.clear();
    }

    pub fn rect(&mut self, val: SceneRect) {
        self.rects.push(val);
    }

    pub fn get_rect_iter(&self) -> Iter<'_, SceneRect> {
        self.rects.iter()
    }

    pub fn get_mut_rect_iter(&mut self) -> IterMut<'_, SceneRect> {
        self.rects.iter_mut()
    }
}
