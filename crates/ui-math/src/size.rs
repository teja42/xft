use std::ops::{Add, Sub, Mul, Div};

#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
pub struct Size<U: Copy + Clone> {
    pub width: U,
    pub height: U,
}

impl<U: Copy + Clone> Size<U> {
    pub fn new(width: U, height: U) -> Self {
        Self { width, height }
    }
}

macro_rules! size_ops {
    ($trait:ident, $method:ident, $op: tt) => {
        impl<U: $trait<Output = U> + Copy> $trait for Size<U> {
            type Output = Self;

            fn $method(self, rhs: Self) -> Self {
                Self {
                    width: self.width $op rhs.width,
                    height: self.height $op rhs.height,
                }
            }
        }
    };
}

size_ops!(Add, add, +);
size_ops!(Sub, sub, -);
size_ops!(Mul, mul, *);
size_ops!(Div, div, /);
