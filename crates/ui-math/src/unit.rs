#[deny(missing_docs)]

use std::ops::{Add, Sub, Mul, Div, Neg};

#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
pub struct Pixel(pub f32);

impl Pixel {
    pub fn to_scaled(&self, scale: f64) -> f32 {
        self.0 * scale as f32
    }
}

impl Add for Pixel {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Pixel(self.0 + rhs.0)
    }
}

impl Sub for Pixel {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Pixel(self.0 - rhs.0)
    }
}

impl Mul for Pixel {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Pixel(self.0 * rhs.0)
    }
}

impl Div for Pixel {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Pixel(self.0 / rhs.0)
    }
}

impl Neg for Pixel {
    type Output = Pixel;
    fn neg(self) -> Self::Output {
        Pixel(-self.0)
    }
}

impl From<Pixel> for f32 {
    fn from(value: Pixel) -> Self {
        value.0
    }
}

impl Ord for Pixel {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).expect("Failed to compare. Pixels value is NaN. This is a bug.")
    }
}

impl Eq for Pixel {}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct ScaledPixel(pub f32);

impl ScaledPixel {
    pub fn to_logical(&self, scale: f64) -> Pixel {
        Pixel((self.0 as f64 / scale) as f32)
    }

    pub fn snap(&self) -> f32 {
        self.0.round().max(1.0)
    }
}

impl Add for ScaledPixel {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        ScaledPixel(self.0 + rhs.0)
    }
}

impl Sub for ScaledPixel {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        ScaledPixel(self.0 - rhs.0)
    }
}

impl Mul for ScaledPixel {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        ScaledPixel(self.0 * rhs.0)
    }
}

impl Div for ScaledPixel {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        ScaledPixel(self.0 / rhs.0)
    }
}

impl Neg for ScaledPixel {
    type Output = Self;
    fn neg(self) -> Self::Output {
        ScaledPixel(-self.0)
    }
}

impl From<ScaledPixel> for f32 {
    fn from(value: ScaledPixel) -> Self {
        value.0
    }
}

impl Ord for ScaledPixel {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).expect("Failed to compare. ScaledPixel value is NaN. This is a bug.")
    }
}

impl Eq for ScaledPixel{}

#[cfg(test)]
mod tests {
    use super::Pixel;

    #[test]
    pub fn scale() {
        let p = Pixel(20.0);

        assert_eq!(p.to_scaled(2.0), 40.0);
        assert_eq!(p.to_scaled(1.5), 30.0);
    }

    #[test]
    pub fn add() {
        let p1 = Pixel(13.0);
    
        assert_eq!(p1 + Pixel(2.0), Pixel(15.0));
        assert_eq!(p1 + Pixel(3.1), Pixel(16.1));
        assert_eq!(p1 + Pixel(-23.0), Pixel(-10.0));
    }

    #[test]
    pub fn sub() {
        let p = Pixel(2.0);

        assert_eq!(p - Pixel(3.0), Pixel(-1.0));
        assert_eq!(p - Pixel(1.0), Pixel(1.0));
    }

    #[test]
    pub fn mul() {
        let p = Pixel(2.0);

        assert_eq!(p * Pixel(2.0), Pixel(4.0));
        assert_eq!(p * Pixel(0.5), Pixel(1.0));
        assert_eq!(p * Pixel(12.0), Pixel(24.0));
    }

    #[test]
    pub fn div() {
        let p = Pixel(24.0);

        assert_eq!(p / Pixel(2.0), Pixel(12.0));
        assert_eq!(p / Pixel(1.0/10.0), Pixel(240.0));
    }
}
