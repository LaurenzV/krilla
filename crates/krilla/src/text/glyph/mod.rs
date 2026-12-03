use std::ops::Range;

use tiny_skia_path::FiniteF32;

use crate::color::rgb;
use crate::geom::{Point, Rect, Transform};
use crate::graphic::Graphic;
use crate::surface::{Location, Surface};
use crate::text::Font;

#[cfg(feature = "raster-images")]
pub(crate) mod bitmap;
pub(crate) mod colr;
pub(crate) mod outline;
pub(crate) mod svg;

/// A glyph ID.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, PartialOrd, Ord)]
pub struct GlyphId(u32);

impl GlyphId {
    /// Create a new glyph ID.
    pub fn new(id: u32) -> Self {
        Self(id)
    }

    /// Get the glyph ID as a u32.
    pub fn to_u32(&self) -> u32 {
        self.0
    }

    pub(crate) fn to_skrifa(self) -> skrifa::GlyphId {
        skrifa::GlyphId::new(self.0)
    }
}

/// Draw a color glyph to a surface.
pub(crate) fn draw_color_glyph(
    font: Font,
    context_color: rgb::Color,
    glyph: GlyphId,
    base_transform: Transform,
    surface: &mut Surface,
) -> Option<()> {
    surface.push_transform(&base_transform);
    surface.push_transform(&Transform::from_scale(1.0, -1.0));

    // Note: See the comment in krilla-svg in `render_svg_glyph` for why we prefer
    // COLR over SVG. For Noto Color Emoji specifically, using SVG will be slow when
    // rendering multiple glyphs.
    let drawn = colr::draw_glyph(font.clone(), context_color, glyph, surface)
        .or_else(|| svg::draw_glyph(font.clone(), context_color, glyph, surface))
        .or_else(|| {
            #[cfg(feature = "raster-images")]
            let res = bitmap::draw_glyph(font.clone(), glyph, surface);

            #[cfg(not(feature = "raster-images"))]
            let res = None;

            res
        });

    surface.pop();
    surface.pop();

    drawn
}

pub(crate) fn should_outline(font: &Font, glyph: GlyphId) -> bool {
    let has_svg = svg::has_svg_data(font, glyph);
    let has_colr = colr::has_colr_data(font, glyph);
    #[cfg(feature = "raster-images")]
    let has_bitmap = bitmap::has_bitmap_data(font, glyph);
    #[cfg(not(feature = "raster-images"))]
    let has_bitmap = false;
    font.font_info().can_be_cid_font() && !has_svg && !has_colr && !has_bitmap
}

/// Draw a color glyph or outline glyph to a surface.
pub(crate) fn draw_glyph(
    font: Font,
    context_color: rgb::Color,
    glyph: GlyphId,
    base_transform: Transform,
    surface: &mut Surface,
) -> Option<()> {
    draw_color_glyph(font.clone(), context_color, glyph, base_transform, surface)
        .or_else(|| outline::draw_glyph(font, glyph, base_transform, surface))
}

/// A glyph with certain properties.
pub trait Glyph {
    /// The glyph ID of the glyph.
    fn glyph_id(&self) -> GlyphId;
    /// The range of bytes in the original text covered by the cluster that the glyph
    /// belongs to.
    fn text_range(&self) -> Range<usize>;
    /// The advance in the x direction of the glyph, at the given font size.
    fn x_advance(&self, size: f32) -> f32;
    /// The offset in the x direction of the glyph, at the given font size.
    fn x_offset(&self, size: f32) -> f32;
    /// The offset in the y direction of the glyph, at the given font size.
    fn y_offset(&self, size: f32) -> f32;
    /// The advance in the y direction of the glyph, at the given font size.
    fn y_advance(&self, size: f32) -> f32;
    /// A location identifying the glyph. If set, `krilla` will automatically call
    /// `set_location` before processing the glyph.
    fn location(&self) -> Option<crate::surface::Location>;
    /// Artwork drawn in place of the font's own drawing of this glyph.
    ///
    /// See [`GlyphAppearance`] for what stays the same and what changes.
    fn appearance(&self) -> Option<&GlyphAppearance> {
        None
    }
}

/// Artwork that replaces how a glyph looks without changing what it is.
///
/// A glyph with an appearance remains real text: it keeps its font, glyph ID,
/// advances, Unicode mapping and tagging, so viewers select, search, copy and
/// read it aloud exactly once. Only the drawing changes. This makes any vector,
/// color or raster artwork usable as a glyph, at full fidelity.
///
/// The artwork is drawn like a color glyph: its graphic owns its paint, so the
/// surface's fill and stroke paints don't apply to it.
///
/// The graphic uses krilla's usual y-down coordinates, with its origin at the
/// glyph's origin on the baseline and `units_per_em` graphic units per em.
/// Its ink may reach anywhere; it is independent of the glyph's advance.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GlyphAppearance {
    graphic: Graphic,
    units_per_em: FiniteF32,
}

impl GlyphAppearance {
    /// Create an appearance from a graphic laid out at `units_per_em` units per em.
    ///
    /// Returns `None` unless `units_per_em` is finite and positive, and large
    /// enough that scaling into any font's units stays finite.
    pub fn new(graphic: Graphic, units_per_em: f32) -> Option<Self> {
        let units_per_em = FiniteF32::new(units_per_em)?;
        // OpenType stores units per em in a `u16`.
        let largest_scale = f32::from(u16::MAX) / units_per_em.get();
        (units_per_em.get() > 0.0 && largest_scale.is_finite()).then_some(Self {
            graphic,
            units_per_em,
        })
    }

    /// The artwork.
    pub fn graphic(&self) -> &Graphic {
        &self.graphic
    }

    /// How many graphic units make up one em.
    pub fn units_per_em(&self) -> f32 {
        self.units_per_em.get()
    }

    /// Maps the graphic onto a glyph drawn at `origin` with `font_size`.
    pub(crate) fn placement(&self, origin: Point, font_size: f32) -> Transform {
        let scale = font_size / self.units_per_em();
        Transform::from_row(scale, 0.0, 0.0, scale, origin.x, origin.y)
    }

    /// The area actually inked when drawn at `origin` with `font_size`.
    pub(crate) fn ink_bounds(&self, origin: Point, font_size: f32) -> Option<Rect> {
        if self.graphic.x_object.is_empty() {
            return None;
        }
        let placement = self.placement(origin, font_size);
        self.graphic.x_object.bbox().transform(placement)
    }
}

/// A glyph drawn with its own [`GlyphAppearance`] rather than the font's.
#[derive(Debug, Clone)]
pub struct PaintedGlyph<G = KrillaGlyph> {
    /// The glyph whose metrics and text are kept.
    pub glyph: G,
    /// What is drawn in its place.
    pub appearance: GlyphAppearance,
}

impl<G: Glyph> Glyph for PaintedGlyph<G> {
    fn glyph_id(&self) -> GlyphId {
        self.glyph.glyph_id()
    }

    fn text_range(&self) -> Range<usize> {
        self.glyph.text_range()
    }

    fn x_advance(&self, size: f32) -> f32 {
        self.glyph.x_advance(size)
    }

    fn x_offset(&self, size: f32) -> f32 {
        self.glyph.x_offset(size)
    }

    fn y_offset(&self, size: f32) -> f32 {
        self.glyph.y_offset(size)
    }

    fn y_advance(&self, size: f32) -> f32 {
        self.glyph.y_advance(size)
    }

    fn location(&self) -> Option<Location> {
        self.glyph.location()
    }

    fn appearance(&self) -> Option<&GlyphAppearance> {
        Some(&self.appearance)
    }
}

/// Pairs each glyph with the user-space point it is drawn from.
///
/// Glyph offsets and advances point upwards, while user space points down.
pub(crate) fn glyph_origins<'a, G: Glyph>(
    start: Point,
    font_size: f32,
    glyphs: &'a [G],
) -> impl Iterator<Item = (&'a G, Point)> + 'a {
    glyphs.iter().scan(start, move |pen, glyph| {
        let origin = Point::from_xy(
            pen.x + glyph.x_offset(font_size),
            pen.y - glyph.y_offset(font_size),
        );
        pen.x += glyph.x_advance(font_size);
        pen.y -= glyph.y_advance(font_size);
        Some((glyph, origin))
    })
}

/// Whether the surface's fill and stroke paint this glyph.
///
/// Appearances and color glyphs bring their own paint; only plain outlines don't.
pub(crate) fn takes_surface_paint(glyph: &impl Glyph, font: &Font) -> bool {
    glyph.appearance().is_none() && should_outline(font, glyph.glyph_id())
}

/// A glyph type that implements `Glyph`.
///
/// You can use it if you don't  have your own type of glyph that you want to use.
#[derive(Debug, Clone)]
pub struct KrillaGlyph {
    /// The glyph ID of the glyph.
    pub glyph_id: GlyphId,
    /// The range in the original text that corresponds to the
    /// cluster of the glyph.
    pub text_range: Range<usize>,
    /// The advance of the glyph.
    pub x_advance: f32,
    /// The x offset of the glyph.
    pub x_offset: f32,
    /// The y offset of the glyph.
    pub y_offset: f32,
    /// The y advance of the glyph.
    pub y_advance: f32,
    /// The location of the glyph.
    pub location: Option<crate::surface::Location>,
}

impl Glyph for KrillaGlyph {
    fn glyph_id(&self) -> GlyphId {
        self.glyph_id
    }

    fn text_range(&self) -> Range<usize> {
        self.text_range.clone()
    }

    fn x_advance(&self, size: f32) -> f32 {
        self.x_advance * size
    }

    fn x_offset(&self, size: f32) -> f32 {
        self.x_offset * size
    }

    fn y_offset(&self, size: f32) -> f32 {
        self.y_offset * size
    }

    fn y_advance(&self, size: f32) -> f32 {
        self.y_advance * size
    }

    fn location(&self) -> Option<crate::surface::Location> {
        self.location
    }
}

impl KrillaGlyph {
    /// Create a new krilla glyph.
    ///
    /// Important: `x_advance`, `x_offset`, `y_offset` and `y_advance`
    /// need to be normalized, i.e. divided by the units per em!
    pub fn new(
        glyph_id: GlyphId,
        x_advance: f32,
        x_offset: f32,
        y_offset: f32,
        y_advance: f32,
        range: Range<usize>,
        location: Option<crate::surface::Location>,
    ) -> Self {
        Self {
            glyph_id,
            x_advance,
            x_offset,
            y_offset,
            y_advance,
            text_range: range,
            location,
        }
    }
}

/// A glyph that belongs either to a CID font or a Type 3 font.
#[derive(Clone, Copy)]
pub(crate) enum PDFGlyph {
    Type3(u8),
    Cid(u16),
}

impl PDFGlyph {
    /// Encode the glyph into a content stream.
    #[inline(always)]
    pub(crate) fn encode_into(&self, slice: &mut Vec<u8>) {
        match self {
            PDFGlyph::Type3(cg) => slice.push(*cg),
            PDFGlyph::Cid(cid) => {
                slice.push((cid >> 8) as u8);
                slice.push((cid & 0xff) as u8);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::Stream;

    #[test]
    fn appearance_units_per_em() {
        let graphic = Graphic::new(Stream::empty(), false);
        for invalid in [0.0, -100.0, f32::NAN, f32::INFINITY, f32::MIN_POSITIVE] {
            assert!(GlyphAppearance::new(graphic.clone(), invalid).is_none());
        }
        assert!(GlyphAppearance::new(graphic, 1000.0).is_some());
    }
}
