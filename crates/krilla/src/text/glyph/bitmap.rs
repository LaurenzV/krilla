use skrifa::bitmap::{BitmapData, BitmapGlyph, Origin};
use skrifa::MetadataProvider;

use crate::geom::{Size, Transform};
use crate::graphics::image::Image;
use crate::surface::Surface;
use crate::text::Font;
use crate::text::GlyphId;

pub(crate) fn has_bitmap_data(font: &Font, glyph: GlyphId) -> bool {
    // We only support PNG.
    get_bitmap_glyph(font, glyph)
        .is_some_and(|b| matches!(b.data, BitmapData::Png(_)) && has_valid_ppem(&b))
}

pub(crate) fn get_bitmap_glyph(font: &Font, glyph: GlyphId) -> Option<BitmapGlyph<'_>> {
    let bitmap_strikes = font.font_ref().bitmap_strikes();
    bitmap_strikes.glyph_for_size(skrifa::instance::Size::unscaled(), glyph.to_skrifa())
}

fn has_valid_ppem(bitmap_glyph: &BitmapGlyph<'_>) -> bool {
    // A strike with a zero (or non-finite) ppem would produce a degenerate
    // image transform. Treat such glyphs as having no bitmap data so the
    // caller can fall back to another representation.
    bitmap_glyph.ppem_x.is_finite()
        && bitmap_glyph.ppem_y.is_finite()
        && bitmap_glyph.ppem_x > 0.0
        && bitmap_glyph.ppem_y > 0.0
}

/// Draw a bitmap-based glyph on a surface.
pub(crate) fn draw_glyph(font: Font, glyph: GlyphId, surface: &mut Surface) -> Option<()> {
    let metrics = font
        .font_ref()
        .metrics(skrifa::instance::Size::unscaled(), font.location_ref());

    let bitmap_strikes = font.font_ref().bitmap_strikes();
    let bitmap_glyph =
        bitmap_strikes.glyph_for_size(skrifa::instance::Size::unscaled(), glyph.to_skrifa())?;

    let upem = metrics.units_per_em as f32;

    if !has_valid_ppem(&bitmap_glyph) {
        return None;
    }

    match bitmap_glyph.data {
        BitmapData::Png(data) => {
            let image = Image::from_png(data.to_vec().into(), false).ok()?;
            let size = Size::from_wh(image.size().0 as f32, image.size().1 as f32).unwrap();

            // Adapted from vello.
            let outer_bearing = if font.is_apple_color_emoji() {
                (0.0, upem / 8.0)
            } else {
                (bitmap_glyph.bearing_x, -bitmap_glyph.bearing_y)
            };
            let mut transform = Transform::from_translate(outer_bearing.0, outer_bearing.1)
                .pre_concat(Transform::from_scale(
                    upem / bitmap_glyph.ppem_x,
                    upem / bitmap_glyph.ppem_y,
                ))
                .pre_concat(Transform::from_translate(
                    bitmap_glyph.inner_bearing_x,
                    -bitmap_glyph.inner_bearing_y,
                ));

            transform = match bitmap_glyph.placement_origin {
                Origin::TopLeft => transform,
                Origin::BottomLeft => {
                    transform.pre_concat(Transform::from_translate(0.0, -(image.size().1 as f32)))
                }
            };

            surface.push_transform(&transform);
            surface.draw_image(image, size);
            surface.pop();

            Some(())
        }
        BitmapData::Bgra(_) => None,
        BitmapData::Mask(_) => None,
    }
}
