mod unit;
mod point;
mod size;
mod edge;
mod corner;
mod rect;
mod rgbaf32unorm;
mod transform;

pub use unit::Pixel;
pub use unit::ScaledPixel;

pub use point::Point;

pub use size::Size;

pub use edge::Edge;

pub use corner::Corner;

pub use rect::Rect;

pub use rgbaf32unorm::Rgbaf32unorm;

pub use transform::Transform2D;

#[cfg(test)]
mod tests {
    use super::*;

    // Pixel / ScaledPixel

    #[test]
    fn pixel_arithmetic() {
        let a = Pixel(10.0);
        let b = Pixel(3.0);
        assert_eq!(a + b, Pixel(13.0));
        assert_eq!(a - b, Pixel(7.0));
        assert_eq!(a * Pixel(2.0), Pixel(20.0));
        assert_eq!(-a, Pixel(-10.0));
    }

    #[test]
    fn scale_round_trip() {
        let logical = Pixel(100.0);
        let physical = logical.to_scaled(2.0);
        assert_eq!(physical, 200.0);
        let back = ScaledPixel(physical).to_logical(2.0);
        assert!((back.0 - 100.0).abs() < 1e-4, "round-trip drift: {back:?}");
    }

    #[test]
    fn snap_rounds_to_nearest() {
        assert_eq!(ScaledPixel(1.3).snap(), 1.0);
        assert_eq!(ScaledPixel(1.5).snap(), 2.0);
        assert_eq!(ScaledPixel(2.0).snap(), 2.0);
    }

    // Point

    #[test]
    fn point_add_sub() {
        let a: Point<Pixel> = Point::new(Pixel(1.0), Pixel(2.0));
        let b: Point<Pixel> = Point::new(Pixel(3.0), Pixel(4.0));
        assert_eq!(a + b, Point::new(Pixel(4.0), Pixel(6.0)));
        assert_eq!(b - a, Point::new(Pixel(2.0), Pixel(2.0)));
    }

    // Rect

    fn px_rect(x: f32, y: f32, w: f32, h: f32) -> Rect<Pixel> {
        Rect::new(
            Point::new(Pixel(x), Pixel(y)),
            Size::new(Pixel(w), Pixel(h)),
        )
    }

    #[test]
    fn rect_max_edges() {
        let r = px_rect(10.0, 20.0, 100.0, 50.0);
        assert_eq!(r.max_x(), Pixel(110.0));
        assert_eq!(r.max_y(), Pixel(70.0));
    }

    #[test]
    fn rect_contains() {
        let r = px_rect(0.0, 0.0, 100.0, 100.0);
        assert!(r.contains(Point::new(Pixel(50.0), Pixel(50.0))));
        assert!(r.contains(Point::new(Pixel(0.0), Pixel(0.0))));  // boundary
        assert!(r.contains(Point::new(Pixel(100.0), Pixel(100.0)))); // boundary
        assert!(!r.contains(Point::new(Pixel(101.0), Pixel(50.0))));
    }

    #[test]
    fn rect_intersect_overlapping() {
        let a = px_rect(0.0, 0.0, 100.0, 100.0);
        let b = px_rect(50.0, 50.0, 100.0, 100.0);
        let i = a.intersect(&b).expect("should overlap");
        assert_eq!(i, px_rect(50.0, 50.0, 50.0, 50.0));
    }

    #[test]
    fn rect_intersect_non_overlapping() {
        let a = px_rect(0.0, 0.0, 50.0, 50.0);
        let b = px_rect(100.0, 0.0, 50.0, 50.0);
        assert!(a.intersect(&b).is_none());
    }

    #[test]
    fn rect_intersect_touching_edge() {
        // Two rects that share exactly one edge - zero-width result, not None
        // (right == left means width == 0, which fails `right > left`).
        let a = px_rect(0.0, 0.0, 50.0, 50.0);
        let b = px_rect(50.0, 0.0, 50.0, 50.0);
        // They share exactly the line x=50, so no area overlap.
        assert!(a.intersect(&b).is_none());
    }

    #[test]
    fn rect_union() {
        let a = px_rect(0.0, 0.0, 50.0, 50.0);
        let b = px_rect(25.0, 25.0, 50.0, 50.0);
        let u = a.union(&b);
        assert_eq!(u, px_rect(0.0, 0.0, 75.0, 75.0));
    }

    #[test]
    fn rect_inset_shrink() {
        let r = px_rect(0.0, 0.0, 100.0, 100.0);
        let inset = Edge::uniform(Pixel(10.0));
        assert_eq!(r.inset(inset), px_rect(10.0, 10.0, 80.0, 80.0));
    }

    #[test]
    fn rect_inset_expand_with_negative() {
        let r = px_rect(10.0, 10.0, 80.0, 80.0);
        let inset = Edge::uniform(Pixel(-10.0));
        assert_eq!(r.inset(inset), px_rect(0.0, 0.0, 100.0, 100.0));
    }

    #[test]
    fn rect_translate() {
        let r = px_rect(10.0, 20.0, 50.0, 30.0);
        let moved = r.translate(Point::new(Pixel(5.0), Pixel(-5.0)));
        assert_eq!(moved, px_rect(15.0, 15.0, 50.0, 30.0));
    }

    #[test]
    fn rect_is_empty() {
        assert!(px_rect(0.0, 0.0, 0.0, 10.0).is_empty());
        assert!(px_rect(0.0, 0.0, 10.0, 0.0).is_empty());
        assert!(!px_rect(0.0, 0.0, 1.0, 1.0).is_empty());
    }

    // ── Rgba ─────────────────────────────────────────────────────────────────

    #[test]
    fn rgba_white_hex() {
        let white = Rgbaf32unorm::from_hex(0xFFFFFFFF);
        println!("{}, {}", white.r, 1e-5);
        assert!((white.r - 1.0).abs() < 1e-5);
        assert!((white.g - 1.0).abs() < 1e-5);
        assert!((white.b - 1.0).abs() < 1e-5);
        assert!((white.a - 1.0).abs() < 1e-5);
    }

    #[test]
    fn rgba_black_hex() {
        let black = Rgbaf32unorm::from_hex(0x000000FF);
        assert_eq!(black.r, 0.0);
        assert_eq!(black.g, 0.0);
        assert_eq!(black.b, 0.0);
        assert_eq!(black.a, 1.0);
    }

    #[test]
    fn rgba_srgb_linearisation() {
        // sRGB 128 (≈50% grey) linearises to ≈0.2158, not 0.5.
        // This is the key difference between sRGB and linear space.
        let mid = Rgbaf32unorm::from_hex(0x808080FF);
        assert!((mid.r - 0.2158).abs() < 0.001, "r = {}", mid.r);
    }

    // #[test]
    // fn rgba_with_alpha() {
    //     let c = Rgbaf32unorm::WHITE.with_alpha(0.5);
    //     assert!((c.a - 0.5).abs() < 1e-6);
    //     assert_eq!(c.r, 1.0); // rgb unchanged
    // }

    #[test]
    fn rgba_pod_size() {
        assert_eq!(std::mem::size_of::<Rgbaf32unorm>(), 16);
        assert_eq!(std::mem::align_of::<Rgbaf32unorm>(), 4);
    }

    // Transform2D / ortho

    #[test]
    fn ortho_top_left_maps_to_ndc_minus1_plus1() {
        use glam::Vec4;
        let proj = Transform2D::ortho(800.0, 600.0);
        let ndc = proj.mat * Vec4::new(0.0, 0.0, 0.0, 1.0);
        assert!((ndc.x - -1.0).abs() < 1e-5, "x={}", ndc.x);
        assert!((ndc.y -  1.0).abs() < 1e-5, "y={}", ndc.y);
    }

    #[test]
    fn ortho_bottom_right_maps_to_ndc_plus1_minus1() {
        use glam::Vec4;
        let proj = Transform2D::ortho(800.0, 600.0);
        let ndc = proj.mat * Vec4::new(800.0, 600.0, 0.0, 1.0);
        assert!((ndc.x - 1.0).abs() < 1e-5, "x={}", ndc.x);
        assert!((ndc.y - -1.0).abs() < 1e-5, "y={}", ndc.y);
    }

    #[test]
    fn transform2d_pod_size() {
        assert_eq!(std::mem::size_of::<Transform2D>(), 64);
        assert_eq!(std::mem::align_of::<Transform2D>(), 16);
    }

    // Corners / Edges

    #[test]
    fn corners_uniform() {
        let c = Corner::uniform(Pixel(8.0));
        assert_eq!(c.top_left, Pixel(8.0));
        assert_eq!(c.bottom_right, Pixel(8.0));
    }

    #[test]
    fn edges_uniform() {
        let e = Edge::uniform(Pixel(4.0));
        assert_eq!(e.top, Pixel(4.0));
        assert_eq!(e.left, Pixel(4.0));
    }
}
