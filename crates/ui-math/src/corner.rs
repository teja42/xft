#[derive(Debug, Clone, Copy)]
pub struct Corner<U: Copy> {
    pub top_left: U,
    pub top_right: U,
    pub bottom_right: U,
    pub bottom_left: U,
}

impl<U: Copy> Corner<U> {
    pub fn uniform(val: U) -> Self {
        Self {
            top_left: val,
            top_right: val,
            bottom_right: val,
            bottom_left: val,
        }
    }

    pub fn new(top_left: U, top_right: U, bottom_right: U, bottom_left: U) -> Self {
        Self {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        }
    }
}
