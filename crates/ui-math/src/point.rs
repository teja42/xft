use std::ops::{Add, Sub, Neg};

#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
pub struct Point<U: Copy + Clone> {
    pub x: U,
    pub y: U,
}

impl<U: Copy + Clone> Point<U> {
    pub fn new(x: U, y: U) -> Self {
        Self { x, y }
    }
}

impl<U: Add<Output = U> + Copy> Add for Point<U> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<U: Sub<Output = U> + Copy> Sub for Point<U> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<U: Neg<Output = U> + Copy> Neg for Point<U> {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}
