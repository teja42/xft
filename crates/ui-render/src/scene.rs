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
    pub color: Rgbaf32unorm,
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
pub struct SceneRectShadowOffset {
    pub x: ScaledPixel,
    pub y: ScaledPixel,
}

#[derive(Copy, Clone, Debug)]
pub struct SceneRectShadow {
    pub offset: SceneRectShadowOffset,
    pub spread: ScaledPixel,
    pub blur: ScaledPixel,
    pub color: Rgbaf32unorm,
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
    pub outer_shadow: Option<SceneRectShadow>,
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
