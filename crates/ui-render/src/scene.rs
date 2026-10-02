use std::slice::{Iter, IterMut};

use ui_math::{Corner, Edge, Point, Rgbaf32unorm, ScaledPixel};

#[derive(Copy, Clone, Debug)]
pub struct SceneRectOuline {
    pub color: Edge<Rgbaf32unorm>,
    pub width: Edge<ScaledPixel>,
}

impl SceneRectOuline {
    pub fn zero() -> Self {
        Self {
            color: Edge::uniform(Rgbaf32unorm::TRANSPARENT),
            width: Edge::uniform(ScaledPixel(0.0)),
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
}

impl SceneRect {
    pub fn get_outline(&self) -> SceneRectOuline {
        self.outline.unwrap_or(SceneRectOuline::zero())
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
