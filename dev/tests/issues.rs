use ab_glyph::*;
use approx::assert_relative_eq;

/// https://github.com/alexheretic/ab-glyph/issues/29
#[test]
fn ttf_zero_bounding_box_29() {
    let airstrip = FontRef::try_from_slice(include_bytes!("../fonts/airstrip.ttf")).unwrap();

    let outline = airstrip.outline(GlyphId(89)).expect("No outline for glyph");

    assert_relative_eq!(outline.bounds.min.x, 0.0);
    assert_relative_eq!(outline.bounds.max.x, 1102.0);

    assert_relative_eq!(outline.bounds.min.y, 1301.0);
    assert_relative_eq!(outline.bounds.max.y, -3.0);
}

/// https://github.com/alexheretic/ab-glyph/issues/127
#[test]
fn draw_point_on_pixel_edge_127() {
    // A 40x4 rectangle scaled by just under 0.25 horizontally, so its left edge
    // is at 0.24999999px. At x = 100.75 it lands on the pixel edge 101.0:
    // 0.24999999 + 0.75 rounds to 1.0.
    let (left, right, top, bottom) = (1.0, 41.0, 0.0, -4.0);
    let outline = Outline {
        bounds: Rect {
            min: point(left, top),
            max: point(right, bottom),
        },
        curves: vec![
            OutlineCurve::Line(point(left, top), point(left, bottom)),
            OutlineCurve::Line(point(left, bottom), point(right, bottom)),
            OutlineCurve::Line(point(right, bottom), point(right, top)),
            OutlineCurve::Line(point(right, top), point(left, top)),
        ],
    };
    let scale_factor = PxScaleFactor {
        horizontal: 0.249_999_99,
        vertical: 1.0,
    };
    let glyph = GlyphId(0).with_scale_and_position(1.0, point(100.75, 40.0));
    let outlined = OutlinedGlyph::new(glyph, outline, scale_factor);
    assert_eq!(outlined.px_bounds().min, point(101.0, 40.0));

    let mut coverage = 0.0;
    let mut max_coverage = 0.0_f32;
    outlined.draw(|_, _, c| {
        coverage += c;
        max_coverage = max_coverage.max(c);
    });
    // 10px x 4px
    assert_relative_eq!(coverage, 40.0, epsilon = 1e-3);
    assert_relative_eq!(max_coverage, 1.0, epsilon = 1e-3);
}
