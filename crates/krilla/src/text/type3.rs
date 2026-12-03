use std::collections::HashSet;
use std::hash::Hash;
use std::ops::DerefMut;

use pdf_writer::types::{FontFlags, UnicodeCmap};
use pdf_writer::writers::WMode;
use pdf_writer::{Finish, Name, Ref, Str};
use rustc_hash::FxHashMap;
use tiny_skia_path::FiniteF32;

use super::{FontIdentifier, Type3Identifier};
use crate::chunk_container::ChunkContainer;
use crate::color::rgb;
use crate::configure::PdfVersion;
use crate::geom::Path;
use crate::geom::{Rect, Transform};
use crate::graphics::paint::Fill;
use crate::graphics::xobject::XObject;
use crate::resource::ResourceDictionaryBuilder;
use crate::serialize::SerializeContext;
use crate::stream::{FilterStreamBuilder, StreamBuilder};
use crate::surface::Location;
use crate::text::cid::write_cmap_entry;
use crate::text::cid::{CMAP_NAME, IDENTITY_H, SYSTEM_INFO};
use crate::text::outline::glyph_path;
use crate::text::{self, Font};
use crate::text::{Glyph, GlyphAppearance, GlyphId, PDF_UNITS_PER_EM};
use crate::util::NameExt;

pub(crate) type Gid = u8;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub(crate) struct ColoredGlyph {
    pub(crate) glyph_id: GlyphId,
    // Some formats like COLR and SVG allow drawing the same glyph
    // with a different context color, so we need to store that as well.
    pub(crate) context_color: rgb::Color,
}

impl ColoredGlyph {
    pub(crate) fn new(glyph_id: GlyphId, context_color: rgb::Color) -> ColoredGlyph {
        Self {
            glyph_id,
            context_color,
        }
    }
}

/// A glyph program in a Type 3 font.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub(crate) enum Type3Glyph {
    /// Drawn as the font designed it: its color, SVG or bitmap glyph.
    Designed(ColoredGlyph),
    /// Drawn with artwork that replaces the font's.
    Painted {
        appearance: GlyphAppearance,
        /// The shaped advance, in thousandths of an em. It is exact, so text
        /// showing needs no corrections that extraction could mistake for
        /// gaps.
        width: FiniteF32,
        /// The text this glyph stands for. Identical artwork standing for
        /// different text needs its own code, so `ToUnicode` alone maps it.
        text: Box<str>,
    },
    /// An empty glyph half an em wide, at code 0 of every font.
    ///
    /// Poppler can't tell a Type 3 font's text size from its glyph space, so
    /// it scales the size by the first glyph with a width, taken to be half an
    /// em. Without this glyph, that guess varies from font to font, and text in
    /// different fonts falls apart into separate lines on extraction.
    SizeHint,
}

impl Type3Glyph {
    /// The painted Type 3 glyph for `glyph`, if it carries its own appearance.
    pub(crate) fn painted(glyph: &impl Glyph, text: &str) -> Option<Self> {
        let appearance = glyph.appearance()?;
        // Adding 0.0 normalizes -0.0 to +0.0 so `FiniteF32`'s `Hash` and `Eq` agree.
        let width =
            FiniteF32::new(glyph.x_advance(1.0) * PDF_UNITS_PER_EM + 0.0).unwrap_or_default();
        Some(Self::Painted {
            appearance: appearance.clone(),
            width,
            text: text[glyph.text_range()].into(),
        })
    }

    fn is_designed(&self) -> bool {
        matches!(self, Self::Designed(_))
    }

    fn is_painted(&self) -> bool {
        matches!(self, Self::Painted { .. })
    }

    fn width(&self, font: &Font) -> f32 {
        match self {
            Self::Designed(glyph) => {
                font.advance_width(glyph.glyph_id).unwrap_or(0.0) * to_glyph_space(font)
            }
            Self::Painted { width, .. } => width.get(),
            Self::SizeHint => PDF_UNITS_PER_EM / 2.0,
        }
    }

    /// The glyph's drawing and the transform that places it in glyph space,
    /// which has 1000 units per em and points upwards.
    fn program(
        &self,
        font: &Font,
        sc: &mut SerializeContext,
        chunk_container: &mut ChunkContainer,
    ) -> Option<(XObject, Transform)> {
        match self {
            Self::Designed(glyph) => {
                let scale = to_glyph_space(font);
                Some((
                    draw_designed(glyph, font, sc, chunk_container),
                    Transform::from_scale(scale, scale),
                ))
            }
            Self::Painted { appearance, .. } => {
                let scale = PDF_UNITS_PER_EM / appearance.units_per_em();
                Some((
                    appearance.graphic().x_object.clone(),
                    Transform::from_scale(scale, -scale),
                ))
            }
            Self::SizeHint => None,
        }
    }
}

/// Scales the font's units to Type 3 glyph space.
///
/// PDF allows any glyph space for Type 3 fonts, but readers such as Poppler
/// take descriptor metrics as thousandths of an em, as nearly all producers
/// write them, so every Type 3 font uses 1000 units per em.
fn to_glyph_space(font: &Font) -> f32 {
    PDF_UNITS_PER_EM / font.units_per_em()
}

fn draw_designed(
    glyph: &ColoredGlyph,
    font: &Font,
    sc: &mut SerializeContext,
    chunk_container: &mut ChunkContainer,
) -> XObject {
    let mut stream_surface = StreamBuilder::new(sc, chunk_container, Transform::identity());
    let mut surface = stream_surface.surface();

    // In case this returns `None`, the surface is guaranteed to be empty.
    let drawn_color_glyph = text::draw_color_glyph(
        font.clone(),
        glyph.context_color,
        glyph.glyph_id,
        Transform::default(),
        &mut surface,
    );

    if drawn_color_glyph.is_none() {
        // If this code path is reached, either we are dealing with a glyph that has no outline
        // (like .notdef), or it means we tried to create a Type3
        // font from a font that does not have any (valid) color/bitmap/svg table.
        // Therefore, as a last resort we draw the outline glyph as a black glyph.
        // PDF does have the concept of shape glyphs which take the color or where
        // they are drawn from.
        // The problem with those is that they seemingly have very bad viewer support. For
        // example, filled glyphs with gradients become broken in some viewers,
        // and stroking does not work at all consistently. Because of this,
        // we don't bother trying to implement it for now.

        // If this is the case (i.e. no color glyph was drawn, either because no table
        // exists or an error occurred, the surface is guaranteed to be empty.
        // So we can just safely draw the outline glyph instead without having to
        // worry about the surface being "dirty".
        if let Some(path) = glyph_path(font.clone(), glyph.glyph_id) {
            surface.set_fill(Some(Fill::default()));
            surface.set_stroke(None);
            surface.draw_path(&Path(path));
        }
    };

    surface.finish();
    XObject::new(stream_surface.finish(), false, None, None)
}

#[derive(Debug)]
pub(crate) struct Type3Font {
    font: Font,
    glyphs: Vec<Type3Glyph>,
    widths: Vec<f32>,
    cmap_entries: FxHashMap<Gid, (String, Option<Location>)>,
    glyph_set: HashSet<Type3Glyph>,
    index: usize,
}

impl Type3Font {
    pub(crate) fn new(font: Font, index: usize) -> Self {
        let mut type3_font = Self {
            font,
            glyphs: Vec::new(),
            cmap_entries: FxHashMap::default(),
            widths: Vec::new(),
            glyph_set: HashSet::new(),
            index,
        };
        type3_font.add_glyph(Type3Glyph::SizeHint);
        type3_font
    }

    // Unlike CID fonts, the units per em of type 3 fonts does not have to be 1000.
    // However, viewers like Poppler assume it anyway, so we always use 1000.
    pub(crate) fn unit_per_em(&self) -> f32 {
        PDF_UNITS_PER_EM
    }

    pub(crate) fn is_full(&self) -> bool {
        self.count() == 256
    }

    pub(crate) fn count(&self) -> u16 {
        u16::try_from(self.glyphs.len()).unwrap()
    }

    #[inline]
    pub(crate) fn covers(&self, glyph: &Type3Glyph) -> bool {
        self.glyph_set.contains(glyph)
    }

    #[inline]
    pub(crate) fn get_gid(&self, glyph: &Type3Glyph) -> Option<u8> {
        self.glyphs
            .iter()
            .position(|g| g == glyph)
            .and_then(|n| u8::try_from(n).ok())
    }

    #[inline]
    pub(crate) fn add_glyph(&mut self, glyph: Type3Glyph) -> u8 {
        if let Some(pos) = self.get_gid(&glyph) {
            pos
        } else {
            assert!(self.glyphs.len() < 256);

            self.widths.push(glyph.width(&self.font));
            self.glyph_set.insert(glyph.clone());
            self.glyphs.push(glyph);
            u8::try_from(self.glyphs.len() - 1).unwrap()
        }
    }

    pub(crate) fn advance_width(&self, gid: Gid) -> Option<f32> {
        self.widths.get(usize::from(gid)).copied()
    }

    #[inline]
    pub(crate) fn get_codepoints(&self, gid: Gid) -> Option<&str> {
        self.cmap_entries.get(&gid).map(|s| s.0.as_str())
    }

    #[inline]
    pub(crate) fn set_codepoints(&mut self, gid: Gid, text: String, location: Option<Location>) {
        self.cmap_entries.insert(gid, (text, location));
    }

    #[inline]
    pub(crate) fn font(&self) -> Font {
        self.font.clone()
    }

    #[inline]
    pub(crate) fn identifier(&self) -> FontIdentifier {
        FontIdentifier::Type3(Type3Identifier(self.font.clone(), self.index))
    }

    pub(crate) fn serialize(
        &self,
        sc: &mut SerializeContext,
        chunk_container: &mut ChunkContainer,
        root_ref: Ref,
    ) {
        let mut stream_chunk = sc.new_chunk();

        let mut rd_builder = ResourceDictionaryBuilder::new();
        let mut font_bbox = Rect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap();
        // Identical glyph programs, like empty ones, share one stream.
        let mut glyph_stream_refs: FxHashMap<Vec<u8>, Ref> = FxHashMap::default();

        let glyph_streams = self
            .glyphs
            .iter()
            .enumerate()
            .map(|(index, glyph)| {
                let mut content = sc.new_content();

                // I considered writing into the stream directly instead of creating an XObject
                // and showing that, but it seems like many viewers don't like that, and emojis
                // look messed up. Using XObjects seems like the best choice here.
                content.start_color_glyph(self.widths[index]);
                if let Some((x_object, transform)) = glyph.program(&self.font, sc, chunk_container)
                {
                    if !x_object.is_empty() {
                        // Painted glyphs may put their ink anywhere, see below.
                        if let (Type3Glyph::Designed(_), Some(ink)) =
                            (glyph, x_object.bbox().transform(transform))
                        {
                            font_bbox.expand(&ink);
                        }
                        let x_name = rd_builder
                            .register_resource(sc.register_resourceable(chunk_container, x_object));
                        if transform != Transform::identity() {
                            content.transform(transform.to_pdf_transform());
                        }
                        content.x_object(x_name.to_pdf_name());
                    }
                }

                let stream = content.finish();

                *glyph_stream_refs
                    .entry(stream.as_slice().to_vec())
                    .or_insert_with(|| {
                        let font_stream = FilterStreamBuilder::new_from_content_stream(
                            stream.as_slice(),
                            &sc.serialize_settings(),
                        )
                        .finish(&sc.serialize_settings());

                        let stream_ref = sc.new_ref();
                        let mut stream =
                            stream_chunk.stream(stream_ref, font_stream.encoded_data());
                        font_stream.write_filters(stream.deref_mut());

                        stream_ref
                    })
            })
            .collect::<Vec<Ref>>();

        let resource_dictionary = rd_builder.finish();
        let chunk = &mut chunk_container.non_stream.fonts;

        let descriptor_ref = if sc.serialize_settings().pdf_version() >= PdfVersion::Pdf15 {
            Some(sc.new_ref())
        } else {
            None
        };
        let cmap_ref = sc.new_ref();

        let mut flags = FontFlags::empty();
        flags.set(
            FontFlags::SERIF,
            self.font
                .postscript_name()
                .is_some_and(|n| n.contains("Serif")),
        );
        flags.set(FontFlags::FIXED_PITCH, self.font.is_monospaced());
        flags.set(FontFlags::ITALIC, self.font.italic_angle() != 0.0);
        flags.insert(FontFlags::SYMBOLIC);
        flags.insert(FontFlags::SMALL_CAP);

        let italic_angle = self.font.italic_angle();
        // Painted glyphs may put their ink anywhere, which must not stretch the extents
        // viewers select text with. So the ascent and descent only follow glyphs drawn
        // as designed, or else the font's own metrics, and a font with painted glyphs
        // claims no bounding box at all (all zeros mean that no assumptions are made).
        let (ascender, descender) = if self.glyphs.iter().any(Type3Glyph::is_designed) {
            (font_bbox.bottom(), font_bbox.top())
        } else {
            let scale = self.unit_per_em() / self.font.units_per_em();
            (self.font.ascent() * scale, self.font.descent() * scale)
        };
        let font_bbox = if self.glyphs.iter().any(Type3Glyph::is_painted) {
            pdf_writer::Rect::new(0.0, 0.0, 0.0, 0.0)
        } else {
            font_bbox.to_pdf_rect()
        };
        let base_font = base_font_name(&self.font);

        if let Some(descriptor_ref) = descriptor_ref {
            // Write the font descriptor (contains metrics about the font).
            let mut font_descriptor = chunk.font_descriptor(descriptor_ref);
            font_descriptor
                .name(Name(base_font.as_bytes()))
                .flags(flags)
                .bbox(font_bbox)
                .italic_angle(italic_angle)
                .ascent(ascender)
                .descent(descender)
                // Adobe recommends these for tagged PDF for 1.5+ (descriptors for Type3 fonts
                // are only written for 1.5+ in the first place, so no additional checks needed)
                // so we write them as well.
                // Unfortunately we have no way of determining the actual family name, so we just
                // take the next best thing
                .family(Str(base_font.as_bytes()))
                .stretch(
                    match skrifa::attribute::Stretch::new(self.font().stretch()) {
                        skrifa::attribute::Stretch::ULTRA_CONDENSED => {
                            pdf_writer::types::FontStretch::UltraCondensed
                        }
                        skrifa::attribute::Stretch::EXTRA_CONDENSED => {
                            pdf_writer::types::FontStretch::ExtraCondensed
                        }
                        skrifa::attribute::Stretch::CONDENSED => {
                            pdf_writer::types::FontStretch::Condensed
                        }
                        skrifa::attribute::Stretch::SEMI_CONDENSED => {
                            pdf_writer::types::FontStretch::SemiCondensed
                        }
                        skrifa::attribute::Stretch::NORMAL => {
                            pdf_writer::types::FontStretch::Normal
                        }
                        skrifa::attribute::Stretch::SEMI_EXPANDED => {
                            pdf_writer::types::FontStretch::SemiExpanded
                        }
                        skrifa::attribute::Stretch::EXPANDED => {
                            pdf_writer::types::FontStretch::Expanded
                        }
                        skrifa::attribute::Stretch::EXTRA_EXPANDED => {
                            pdf_writer::types::FontStretch::ExtraExpanded
                        }
                        skrifa::attribute::Stretch::ULTRA_EXPANDED => {
                            pdf_writer::types::FontStretch::UltraExpanded
                        }
                        // Fallback
                        _ => pdf_writer::types::FontStretch::Normal,
                    },
                )
                .weight(match self.font.weight() as i32 {
                    150..250 => 200,
                    250..350 => 300,
                    350..450 => 400,
                    450..550 => 500,
                    550..650 => 600,
                    650..750 => 700,
                    750..850 => 800,
                    other => {
                        if other < 150 {
                            100
                        } else {
                            900
                        }
                    }
                });

            font_descriptor.finish();
        }

        let mut type3_font = chunk.type3_font(root_ref);
        resource_dictionary.to_pdf_resources(
            &mut type3_font,
            sc,
            &mut chunk_container.non_stream.resource_dictionaries,
        );

        // See https://github.com/typst/typst/issues/5067 as to why we write this.
        type3_font.name(Name(base_font.as_bytes()));
        type3_font.bbox(font_bbox);
        type3_font.to_unicode(cmap_ref);
        type3_font.matrix(
            Transform::from_scale(1.0 / (self.unit_per_em()), 1.0 / (self.unit_per_em()))
                .to_pdf_transform(),
        );
        type3_font.first_char(0);
        type3_font.last_char(u8::try_from(self.glyphs.len() - 1).unwrap());
        type3_font.widths(self.widths.iter().copied());
        if let Some(descriptor_ref) = descriptor_ref {
            type3_font.font_descriptor(descriptor_ref);
        }

        let mut char_procs = type3_font.char_procs();
        for (gid, ref_) in glyph_streams.iter().enumerate() {
            char_procs.pair(format!("g{gid}").to_pdf_name(), *ref_);
        }
        char_procs.finish();

        let names = (0..self.glyphs.len() as u16)
            .map(|gid| format!("g{gid}"))
            .collect::<Vec<_>>();

        type3_font
            .encoding_custom()
            .differences()
            .consecutive(0, names.iter().map(|n| n.to_pdf_name()));

        type3_font.finish();

        let cmap = {
            let mut cmap = UnicodeCmap::new(CMAP_NAME, SYSTEM_INFO);

            // Code 0 is the size hint, which is never shown.
            for g in 1..self.glyphs.len() {
                let g = u8::try_from(g).unwrap();
                let entry = self.cmap_entries.get(&g);
                write_cmap_entry(&self.font, entry, sc, &mut cmap, g);
            }

            cmap
        };

        let cmap_stream = cmap.finish();
        let cmap_stream =
            FilterStreamBuilder::new_from_content_stream(&cmap_stream, &sc.serialize_settings())
                .finish(&sc.serialize_settings());
        let mut cmap = stream_chunk.cmap(cmap_ref, cmap_stream.encoded_data());
        cmap_stream.write_filters(cmap.deref_mut().deref_mut());
        cmap.writing_mode(WMode::Horizontal);
        cmap.finish();
        chunk_container.streams.fonts.push(stream_chunk);
    }
}

pub(crate) type Type3ID = usize;

// A font can have multiple Type3 fonts, if more than 256 glyphs are used.
// We use this struct to keep track of them.
#[derive(Debug)]
pub(crate) struct Type3FontMapper {
    font: Font,
    fonts: Vec<Type3Font>,
}

impl Type3FontMapper {
    pub(crate) fn new(font: Font) -> Type3FontMapper {
        Self {
            font,
            fonts: Vec::new(),
        }
    }
}

impl Type3FontMapper {
    /// Given a requested glyph coverage, find the corresponding font identifier of the
    /// font that contains it.
    pub(crate) fn id_from_glyph(&self, glyph: &Type3Glyph) -> Option<FontIdentifier> {
        self.fonts
            .iter()
            .position(|f| f.covers(glyph))
            .map(|p| self.fonts[p].identifier())
    }

    /// Given a font identifier, return the corresponding Type3 font if it is part of
    /// that type 3 font mapper.
    pub(crate) fn font_from_id(&self, identifier: FontIdentifier) -> Option<&Type3Font> {
        let pos = self
            .fonts
            .iter()
            .position(|f| f.identifier() == identifier)?;
        self.fonts.get(pos)
    }

    pub(crate) fn font_mut_from_id(
        &mut self,
        identifier: FontIdentifier,
    ) -> Option<&mut Type3Font> {
        let pos = self
            .fonts
            .iter()
            .position(|f| f.identifier() == identifier)?;
        self.fonts.get_mut(pos)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.fonts.is_empty()
    }

    pub(crate) fn fonts(&self) -> &[Type3Font] {
        &self.fonts
    }

    pub(crate) fn add_glyph(&mut self, glyph: Type3Glyph) -> (FontIdentifier, Gid) {
        // If the glyph has already been added, return the font identifier of
        // the type 3 font as well as the Type3 gid in that font.
        if let Some(id) = self.id_from_glyph(&glyph) {
            let gid = self
                .font_from_id(id.clone())
                .unwrap()
                .get_gid(&glyph)
                .unwrap();
            return (id, gid);
        }

        if let Some(last_font) = self.fonts.last_mut() {
            if last_font.is_full() {
                // If the last Type3 font is full, create a new one.
                let mut font = Type3Font::new(self.font.clone(), self.fonts.len());
                let id = font.identifier();
                let gid = font.add_glyph(glyph);
                self.fonts.push(font);
                (id, gid)
            } else {
                // Otherwise, insert it into the last Type3 font.
                let id = last_font.identifier();
                (id, last_font.add_glyph(glyph))
            }
        } else {
            // If not Type3 font exists yet, create a new one.
            let mut font = Type3Font::new(self.font.clone(), self.fonts.len());
            let id = font.identifier();
            let gid = font.add_glyph(glyph);
            self.fonts.push(font);
            (id, gid)
        }
    }
}

pub(crate) fn base_font_name(font: &Font) -> String {
    const REST_LEN: usize = 1 + 1 + IDENTITY_H.len();
    let postscript_name = font.postscript_name().unwrap_or("unknown");

    let max_len = 127 - REST_LEN;

    let trimmed = &postscript_name[..postscript_name.len().min(max_len)];

    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use crate::color::rgb;
    use crate::text::type3::{ColoredGlyph, Type3FontMapper, Type3Glyph};
    use crate::text::Font;
    use crate::text::GlyphId;
    use crate::util::test_utils::NOTO_COLOR_EMOJI_COLR;

    #[test]
    fn type3_more_than_256_glyphs() {
        let font = Font::new(NOTO_COLOR_EMOJI_COLR.clone(), 0).unwrap();
        let mut t3 = Type3FontMapper::new(font.clone());
        let glyph =
            |id| Type3Glyph::Designed(ColoredGlyph::new(GlyphId::new(id), rgb::Color::black()));

        // The first glyph of each font is the size hint.
        for i in 2..257 {
            t3.add_glyph(glyph(i));
        }

        assert_eq!(t3.fonts.len(), 1);
        assert_eq!(t3.fonts[0].add_glyph(glyph(20)), 19);

        t3.add_glyph(glyph(512));
        assert_eq!(t3.fonts.len(), 2);
    }
}
