#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Edge<U: Copy> {
    pub top: U,
    pub right: U,
    pub bottom: U,
    pub left: U,
}

impl<U: Copy> Edge<U> {
    pub fn uniform(val: U) -> Self {
        Self {
            top: val,
            bottom: val,
            left: val,
            right: val,
        }
    }

    pub fn new(top: U, right: U, bottom: U, left: U) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }
}
