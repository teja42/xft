use std::slice::{IterMut, Iter};

use ui_math::{Point, Rgbaf32unorm, ScaledPixel};

#[derive(Copy, Clone, Debug)]
pub struct SceneRect {
    pub origin: Point<ScaledPixel>,
    pub width: ScaledPixel,
    pub height: ScaledPixel,
    pub color: Rgbaf32unorm,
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
