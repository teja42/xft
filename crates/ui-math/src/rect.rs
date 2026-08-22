use crate::{Point, Size, Edge};

use std::fmt::Debug;
use std::ops::{Add, Sub};

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
/// Describes a rectangle whose top-left corner is at orgin.
/// top-right is: (origin.x + size.width, origin.y)
/// bottom-left is: (origin.x, origin.y - size.height)
/// bottom-right is: (origin.x + size.height, origin.y + size.height + size.width)
pub struct Rect<U: Copy> {
    /// Top-left corner of the rectangle
    pub origin: Point<U>,

    /// width and height of the rectangle
    pub size: Size<U>,
}

impl<U: Copy + Add<Output = U> + Sub<Output = U> + PartialOrd + Ord + Debug> Rect<U> {
    pub fn new(origin: Point<U>, size: Size<U>) -> Self {
        Self {
            origin,
            size,
        }
    }

    pub fn max_x(&self) -> U {
        self.origin.x + self.size.width
    }

    pub fn max_y(&self) -> U {
        self.origin.y + self.size.height
    }

    /// Returns `true` if the point lies inside or on the boundary
    /// of the rectangle. Else returns `false` 
    pub fn contains(&self, point: Point<U>) -> bool {
        self.origin.x <= point.x
            && self.max_x() >= point.x
            && self.origin.y <= point.y
            && self.max_y() >= point.y
    }

    /// Returns the largest rectangle that fits entirely within
    /// the 2 rectangles. Returns None if the 2 rectangles do not intersect
    pub fn intersect(&self, other: &Self) -> Option<Self> {
        let min_x = self.origin.x.max(other.origin.x);
        let max_x = self.max_x().min(other.max_x());

        println!("self.max_x = {:?}, other.max_x = {:?}", self.max_x(), other.max_x());
        println!("min_x = {:?}, max_x = {:?}", min_x, max_x);

        let min_y = self.origin.y.max(other.origin.y);
        let max_y = self.max_y().min(other.max_y());

        if min_x < max_x && min_y < max_y {
            Some(Rect{
                origin: Point {
                    x: min_x,
                    y: min_y,
                },
                size: Size {
                    width: max_x - min_x,
                    height: max_y - min_y,
                },
            })
        } else {
            None
        }
    }

    /// Returns the smallest rectangle that contains both the rectangles
    pub fn union(&self, other: &Self) -> Self {
        let min_x = self.origin.x.min(other.origin.x);
        let min_y = self.origin.y.min(other.origin.y);

        let max_x = self.max_x().max(other.max_x());
        let max_y = self.max_y().max(other.max_y());

        Rect {
            origin: Point{
                x: min_x,
                y: min_y,
            },
            size: Size {
                width: max_x - min_x,
                height: max_y - min_y,
            },
        }
    }

    /// Shrinks the rect by the given inset on each side
    /// 
    /// Positive inset shrinks the rect.
    /// Negative inset expands the rect. Useful for outlines.
    /// The rect may end up being a zero or negative size rect if the insets are greater than width/height.
    /// Callers that care about zero or negative size rect need to check that.
    pub fn inset(&self, inset: Edge<U>) -> Self {
        Self {
            origin: Point {
                x: self.origin.x + inset.left,
                y: self.origin.y + inset.top,
            },
            size: Size {
                width: self.size.width - inset.left - inset.right,
                height: self.size.height - inset.top - inset.bottom,
            },
        }
    }

    /// Shifts the rectangle's origin without changing it's size
    pub fn translate(&self, delta: Point<U>) -> Self {
        Self {
            origin: self.origin + delta,
            size: self.size,
        }
    }

    /// Checks if the rectangle has negative or zero size
    pub fn is_empty(&self) -> bool
    where U: Default + PartialOrd {
        self.size.width <= U::default() || self.size.height <= U::default()
    }
}
