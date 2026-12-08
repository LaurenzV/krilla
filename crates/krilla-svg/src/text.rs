use std::collections::hash_map::Entry;
use std::collections::HashMap;

use krilla::color::rgb;
use krilla::geom::Point;
use krilla::num::NormalizedF32;
use krilla::paint::{Fill, Stroke};
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph};
use skrifa::{FontRef, MetadataProvider};
use smallvec::SmallVec;
use usvg::tiny_skia_path::Transform;
use usvg::{FontKey, FontOpticalSizing, FontVariation, PaintOrder, Tree};

use crate::util::{convert_fill, convert_stroke, UsvgTransformExt};
use crate::{path, ProcessContext};

/// Render a text into a surface.
pub(crate) fn render(
    text: &usvg::Text,
    surface: &mut Surface,
    process_context: &mut ProcessContext,
) {
    for span in text.layouted() {
        if !span.visible {
            continue;
        }

        if let Some(overline) = &span.overline {
            path::render(overline, surface, process_context);
        }

        if let Some(underline) = &span.underline {
            path::render(underline, surface, process_context);
        }

        for glyph in &span.positioned_glyphs {
            // Ignore glyph if font can't be fetched.
            let Some(font) = process_context.fonts.retrieve(span, glyph.font) else {
                continue;
            };

            let upem = font.units_per_em();

            // The text transform contains the scale transform `font_size / upem`, we need to invert that
            // so we only get the raw transform to account for the glyph position, and the font size
            // is being taken care of by krilla.
            let transform = glyph.transform().pre_concat(Transform::from_scale(
                upem / span.font_size.get(),
                upem / span.font_size.get(),
            ));

            let Some(inverted) = transform.invert() else {
                continue;
            };

            // We need to apply the inverse transform to fill/stroke because we don't
            // want the paint to be affected by the transform applied to the glyph. See docs
            // of `convert_paint`.
            let fill = span
                .fill
                .as_ref()
                .map(|f| convert_fill(f, surface.stream_builder(), process_context, inverted));

            let stroke = span
                .stroke
                .as_ref()
                .map(|s| convert_stroke(s, surface.stream_builder(), process_context, inverted));

            let embed_text = process_context.svg_settings.embed_text;
            let draw = |surface: &mut Surface,
                        fill: Option<Fill>,
                        stroke: Option<Stroke>,
                        embed_text: bool| {
                surface.set_fill(fill);
                surface.set_stroke(stroke);
                surface.draw_glyphs(
                    Point::from_xy(0.0, 0.0),
                    &[KrillaGlyph::new(
                        GlyphId::new(glyph.id.0),
                        // Don't care about those, since we render only one glyph.
                        0.0,
                        0.0,
                        0.0,
                        0.0,
                        0..glyph.text.len(),
                        None,
                    )],
                    font.clone(),
                    &glyph.text,
                    span.font_size.get(),
                    !embed_text,
                );
            };

            surface.push_transform(&transform.to_krilla());

            match (fill, stroke) {
                // Emulate invisible glyph by drawing it with an opacity of zero.
                (None, None) => {
                    let fill = Fill {
                        paint: rgb::Color::new(0, 0, 0).into(),
                        opacity: NormalizedF32::ZERO,
                        rule: Default::default(),
                    };
                    draw(surface, Some(fill), None, embed_text);
                }
                (Some(fill), Some(stroke))
                    if matches!(span.paint_order, PaintOrder::StrokeAndFill) =>
                {
                    // Always outline the stroke, so that the text isn't embedded twice.
                    draw(surface, None, Some(stroke), false);
                    draw(surface, Some(fill), None, embed_text);
                }
                (fill, stroke) => draw(surface, fill, stroke, embed_text),
            }

            surface.pop();
        }

        if let Some(line_through) = &span.line_through {
            path::render(line_through, surface, process_context);
        }
    }
}

/// Manages the krilla fonts used by an SVG.
pub(crate) struct Fonts<'a> {
    tree: &'a Tree,
    fonts: HashMap<FontInstance, Option<Font>>,
    supported_axes: HashMap<FontKey, SmallVec<[[u8; 4]; 2]>>,
}

/// Identifies a font at specific variation coordinates.
type FontInstance = (FontKey, FontVariations);
type FontVariations = SmallVec<[FontVariation; 2]>;

impl<'a> Fonts<'a> {
    pub(crate) fn new(tree: &'a Tree) -> Self {
        Self {
            tree,
            fonts: HashMap::new(),
            supported_axes: HashMap::new(),
        }
    }

    /// Retrieves the font identified by `key` from the cache or loads it.
    fn retrieve(&mut self, span: &usvg::layout::Span, key: FontKey) -> Option<Font> {
        let variations = self.resolve_variations(span, key);
        match self.fonts.entry((key, variations)) {
            Entry::Occupied(entry) => entry.get().clone(),
            Entry::Vacant(entry) => {
                let font = self.tree.font(key).and_then(|data| {
                    let coords: SmallVec<[_; 2]> = entry
                        .key()
                        .1
                        .iter()
                        .map(|var| (krilla::text::Tag::new(&var.tag), var.value))
                        .collect();
                    Font::new_variable(data.data.clone().into(), data.index, &coords)
                });

                entry.insert(font.clone());
                font
            }
        }
    }

    /// Resolves which variations are applicable for the given font (filtering out undefined axis
    /// values and taking into account optical sizing).
    fn resolve_variations(&mut self, span: &usvg::layout::Span, key: FontKey) -> FontVariations {
        let supported_axes = self.supported_axes.entry(key).or_insert_with(|| {
            self.tree
                .font(key)
                .and_then(|data| FontRef::from_index(data.as_bytes(), data.index).ok())
                .into_iter()
                .flat_map(|font| font.axes().iter())
                .map(|axis| axis.tag().to_be_bytes())
                .collect()
        });
        let is_supported = |tag| supported_axes.contains(tag);

        let mut variations: FontVariations = span
            .variations
            .iter()
            .filter(|var| is_supported(&var.tag))
            .copied()
            .collect();

        // Set the font size for optical sizing if desired, supported, and not manually set.
        const OPSZ: &[u8; 4] = b"opsz";
        if span.font_optical_sizing == FontOpticalSizing::Auto
            && is_supported(OPSZ)
            && !variations.iter().any(|v| v.tag == *OPSZ)
        {
            variations.push(FontVariation {
                tag: *OPSZ,
                value: span.font_size.get(),
            });
        }

        variations
    }
}
