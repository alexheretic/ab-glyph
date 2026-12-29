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

/// https://github.com/alexheretic/ab-glyph/issues/36
#[test]
fn raster_image_strikes() {
    // Synthetic sbix font: U+25A0 has a red 2x2 and a blue 4x4 PNG.
    let font = FontRef::try_from_slice(include_bytes!("../fonts/square.ttf")).unwrap();
    let id = font.glyph_id('■');
    for (requested, size, rgb) in [
        (2, 2, [255, 0, 0]),
        (3, 4, [0, 0, 255]),
        (u16::MAX, 4, [0, 0, 255]),
    ] {
        let img = font.glyph_raster_image2(id, requested).unwrap();
        assert!(matches!(img.format, GlyphImageFormat::Png));
        assert_eq!(img.origin, point(1.0, -1.0));
        assert_eq!(
            (img.width, img.height, img.pixels_per_em),
            (size, size, size)
        );
        let pixels = image::load_from_memory(img.data).unwrap().to_rgb8();
        assert_eq!(pixels.dimensions(), (size.into(), size.into()));
        assert!(pixels.pixels().all(|pixel| pixel.0 == rgb));
    }
    assert!(font.glyph_raster_image2(GlyphId(0), 2).is_none());
}
