use krilla::configure::{
    Accessibility, Archival, Configuration, ConfigurationBuilder, ValidationError,
};
use krilla::error::KrillaError;
use krilla::geom::Point;
use krilla::outline::Outline;
use krilla::paint::{Fill, LinearGradient, Stroke};
use krilla::tagging::{ContentTag, SpanTag, TagTree};
use krilla::text::{Font, GlyphId, KrillaGlyph, TextDirection};
use krilla::{Document, SerializeSettings};

use super::type3::font_with_fs_type;

fn configurations() -> Vec<(&'static str, Configuration)> {
    let mut configs = vec![
        ("plain", Configuration::default()),
        (
            "ua1",
            ConfigurationBuilder::new()
                .with_accessibility_validator(Accessibility::UA1)
                .finish()
                .unwrap(),
        ),
    ];
    for (name, archival) in [
        ("a1a", Archival::A1_A),
        ("a1b", Archival::A1_B),
        ("a2a", Archival::A2_A),
        ("a2b", Archival::A2_B),
        ("a2u", Archival::A2_U),
        ("a3a", Archival::A3_A),
        ("a3b", Archival::A3_B),
        ("a3u", Archival::A3_U),
        ("a4", Archival::A4),
    ] {
        configs.push((
            name,
            ConfigurationBuilder::new()
                .with_archival_validator(archival)
                .finish()
                .unwrap(),
        ));
    }
    configs.push((
        "a3a_ua1",
        ConfigurationBuilder::new()
            .with_archival_validator(Archival::A3_A)
            .with_accessibility_validator(Accessibility::UA1)
            .finish()
            .unwrap(),
    ));
    configs
}

fn document(config: Configuration, fonts: &[Font], complex: bool, convert: bool) -> Document {
    let mut document = Document::new_with(SerializeSettings {
        configuration: config,
        convert_restricted_fonts_to_type3: convert,
        xmp_metadata: true,
        ..crate::settings_1()
    });
    document.set_metadata(crate::metadata_2());
    document.set_outline(Outline::new());
    let mut tree = TagTree::new();
    let mut page = document.start_page();
    let mut surface = page.surface();
    for (index, font) in fonts.iter().enumerate() {
        let id = surface.start_tagged(ContentTag::Span(SpanTag::empty()));
        surface.set_fill(Some(if complex {
            Fill {
                paint: LinearGradient {
                    x1: 0.0,
                    y1: 0.0,
                    x2: 160.0,
                    y2: 0.0,
                    transform: Default::default(),
                    spread_method: Default::default(),
                    stops: crate::stops_with_3_solid_1(),
                    anti_alias: false,
                }
                .into(),
                ..Default::default()
            }
        } else {
            crate::blue_fill(1.0)
        }));
        surface.set_stroke(complex.then(|| Stroke {
            width: 1.0,
            ..Default::default()
        }));
        surface.draw_text(
            Point::from_xy(20.0, 50.0 + index as f32 * 50.0),
            font.clone(),
            24.0,
            "Ag Ag",
            false,
            TextDirection::Auto,
        );
        surface.end_tagged();
        tree.push(id);
    }
    surface.finish();
    page.finish();
    document.set_tag_tree(tree);
    document
}

fn assert_representation(pdf: &[u8], type3: bool) {
    let pdf = String::from_utf8_lossy(pdf);
    assert_eq!(pdf.contains("/Subtype /Type3"), type3);
    assert_eq!(pdf.contains("/FontFile"), !type3);
    assert_eq!(pdf.contains("/Subtype /Type0"), !type3);
    assert!(pdf.contains("/ToUnicode"));
}

#[test]
fn restricted_font_conversion_validation_matrix() {
    for (format, data) in [
        ("ttf", &*crate::NOTO_SANS),
        ("cff", &*crate::LATIN_MODERN_ROMAN),
        ("ttf_variable", &*crate::NOTO_SANS_VAR),
        ("cff2_variable", &*crate::CANTARELL_VAR),
    ] {
        let font = font_with_fs_type(data, Some(2));
        for (name, config) in configurations() {
            for convert in [false, true] {
                for relaxed in [false, true] {
                    let document = document(config, &[font.clone()], false, convert);
                    let result = if relaxed {
                        document
                            .finish_relaxed()
                            .map(|(pdf, report)| (pdf, report.into_iter().collect::<Vec<_>>()))
                    } else {
                        document.finish().map(|pdf| (pdf, Vec::new()))
                    };
                    let invalid = !convert && name != "plain";
                    if invalid && !relaxed {
                        let KrillaError::Validation(report) = result.unwrap_err() else {
                            panic!("expected validation failure")
                        };
                        assert_eq!(
                            report.into_iter().collect::<Vec<_>>(),
                            vec![(
                                ValidationError::RestrictedLicense(font.clone()),
                                config.validators()
                            )]
                        );
                        continue;
                    }
                    let (pdf, report) = result.unwrap();
                    assert_representation(&pdf, convert);
                    if invalid {
                        assert_eq!(
                            report,
                            vec![(
                                ValidationError::RestrictedLicense(font.clone()),
                                config.validators()
                            )]
                        );
                    } else {
                        assert!(report.is_empty());
                    }
                    let text = String::from_utf8_lossy(&pdf);
                    assert_eq!(
                        text.contains("pdfuaid:part"),
                        config.validators().accessibility().is_some() && !invalid
                    );
                    assert_eq!(
                        text.contains("pdfaid:part"),
                        config.validators().archival().is_some() && !invalid
                    );
                    if crate::STORE.is_some() && convert && !relaxed && name != "plain" {
                        crate::write_snapshot_to_store(
                            &format!("validate_restricted_{format}_{name}"),
                            &pdf,
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn restricted_font_conversion_is_document_local() {
    assert!(!SerializeSettings::default().convert_restricted_fonts_to_type3);
    for data in [
        &*crate::NOTO_SANS,
        &*crate::LATIN_MODERN_ROMAN,
        &*crate::NOTO_SANS_VAR,
        &*crate::CANTARELL_VAR,
    ] {
        let font = font_with_fs_type(data, Some(2));
        for first in [false, true] {
            // Keep both documents alive, then finish in reverse order. The same
            // underlying Font must not carry either document's conversion choice.
            let first_doc = document(Configuration::default(), &[font.clone()], false, first);
            let second_doc = document(Configuration::default(), &[font.clone()], false, !first);
            assert_representation(&second_doc.finish().unwrap(), !first);
            assert_representation(&first_doc.finish().unwrap(), first);
        }
    }
}

#[test]
fn unrestricted_fonts_keep_native_embedding() {
    for data in [
        &*crate::NOTO_SANS,
        &*crate::LATIN_MODERN_ROMAN,
        &*crate::NOTO_SANS_VAR,
        &*crate::CANTARELL_VAR,
    ] {
        for flags in [
            None,
            Some(0),
            Some(4),
            Some(8),
            Some(6),
            Some(10),
            Some(14),
            Some(0x100),
            Some(0x200),
        ] {
            let native = font_with_fs_type(data, flags);
            let fonts = vec![native; 3];
            let baseline = document(Configuration::default(), &fonts, false, false)
                .finish()
                .unwrap();
            let converted = document(Configuration::default(), &fonts, false, true)
                .finish()
                .unwrap();
            assert_eq!(baseline, converted);
            let text = String::from_utf8_lossy(&converted);
            assert_eq!(text.matches("/Subtype /Type0").count(), 1);
            assert_eq!(text.matches("/FontFile").count(), 1);
            assert!(!text.contains("/Subtype /Type3"));
        }
    }
}

#[test]
fn restricted_color_glyphs_keep_their_representation() {
    for data in [&*crate::TWITTER_COLOR_EMOJI, &*crate::NOTO_COLOR_EMOJI_COLR] {
        let font = font_with_fs_type(data, Some(2));
        let render = |convert| {
            let mut document = Document::new_with(SerializeSettings {
                convert_restricted_fonts_to_type3: convert,
                ..crate::settings_1()
            });
            let mut page = document.start_page();
            let mut surface = page.surface();
            surface.draw_text(
                Point::from_xy(20.0, 50.0),
                font.clone(),
                24.0,
                "😀😃",
                false,
                TextDirection::Auto,
            );
            surface.finish();
            page.finish();
            document.finish().unwrap()
        };
        assert_eq!(render(false), render(true));
    }
}

#[test]
fn restricted_color_glyphs_preserve_font_palettes() {
    use krilla::color::rgb;
    use krilla::num::NormalizedF32;
    use krilla::text::Palette;

    let font = font_with_fs_type(&crate::COLR_EXTRA, Some(2));
    let render = |convert, palette: Option<Palette>| {
        let mut document = Document::new_with(SerializeSettings {
            convert_restricted_fonts_to_type3: convert,
            ..crate::settings_1()
        });
        let mut page = document.start_page();
        let mut surface = page.surface();
        surface.set_font_palette(palette);
        surface.draw_glyphs(
            Point::from_xy(20.0, 50.0),
            &[KrillaGlyph::new(
                GlyphId::new(1),
                0.0,
                0.0,
                0.0,
                0.0,
                0..1,
                None,
            )],
            font.clone(),
            "A",
            40.0,
            false,
        );
        surface.finish();
        page.finish();
        document.finish().unwrap()
    };
    let default = render(false, None);
    for palette in [
        Palette::new(1),
        Palette::new_with_overrides(
            1,
            &[(
                1,
                rgb::Color::new(128, 0, 128),
                NormalizedF32::new(0.5).unwrap(),
            )],
        ),
    ] {
        let pdf = render(false, Some(palette.clone()));
        assert_ne!(pdf, default);
        assert_eq!(pdf, render(true, Some(palette)));
    }
}

#[test]
fn restricted_font_complex_paints_validation() {
    let font = font_with_fs_type(&crate::NOTO_SANS, Some(2));
    for (name, config) in configurations() {
        let pdf = document(config, &[font.clone()], true, true)
            .finish()
            .unwrap();
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("/ActualText (Ag Ag)"));
        assert!(!text.contains("/FontFile"));
        assert!(text.contains("/MCID 0"));
        if crate::STORE.is_some() && name != "plain" {
            crate::write_snapshot_to_store(&format!("validate_restricted_paths_{name}"), &pdf);
        }
    }
}

#[test]
fn restricted_font_conversion_keeps_other_validation_errors() {
    let font = font_with_fs_type(&crate::NOTO_SANS, Some(2));
    let config = ConfigurationBuilder::new()
        .with_accessibility_validator(Accessibility::UA1)
        .finish()
        .unwrap();
    let mut document = document(config, &[font], false, true);
    document.set_metadata(krilla::metadata::Metadata::new());
    let (pdf, report) = document.finish_relaxed().unwrap();
    assert!(report
        .into_iter()
        .any(|(error, _)| error == ValidationError::NoDocumentTitle));
    assert!(!String::from_utf8_lossy(&pdf).contains("pdfuaid:part"));
}

#[test]
fn type3_path_replacements_use_glyph_ranges() {
    let font = font_with_fs_type(&crate::NOTO_SANS, Some(2));
    let mut document = Document::new_with(crate::settings_restricted_type3());
    let mut page = document.start_page();
    let mut surface = page.surface();
    surface.set_stroke(Some(Stroke::default()));
    let id = surface.start_tagged(ContentTag::Span(SpanTag::empty()));
    // RTL order, a repeated cluster, a disjoint range, and multi-byte UTF-8.
    let glyphs = [8..10, 8..10, 2..4]
        .map(|range| KrillaGlyph::new(GlyphId::new(36), 1.0, 0.0, 0.0, 0.0, range, None));
    surface.draw_glyphs(
        Point::from_xy(20.0, 50.0),
        &glyphs,
        font,
        "xxé____ßyy",
        24.0,
        false,
    );
    surface.end_tagged();
    surface.finish();
    page.finish();
    let mut tree = TagTree::new();
    tree.push(id);
    document.set_tag_tree(tree);
    let pdf = document.finish().unwrap();
    let text = String::from_utf8_lossy(&pdf);
    // Non-ASCII TextStr is encoded as a UTF-16BE hexadecimal string.
    assert!(text.contains("/ActualText <FEFF00E900DF>"), "{text}");
    assert_eq!(text.matches("/MCID").count(), 1);
    assert!(!text.contains("/FontFile"));
}

#[test]
fn type3_path_replacements_validate_text() {
    let font = font_with_fs_type(&crate::NOTO_SANS, Some(2));
    let config = ConfigurationBuilder::new()
        .with_accessibility_validator(Accessibility::UA1)
        .finish()
        .unwrap();
    for (text, glyph_id, expected) in [
        (
            "",
            GlyphId::new(36),
            ValidationError::NoCodepointMapping(font.clone(), GlyphId::new(36), None),
        ),
        (
            "\0",
            GlyphId::new(36),
            ValidationError::InvalidCodepointMapping(font.clone(), GlyphId::new(36), '\0', None),
        ),
        (
            "A",
            GlyphId::new(0),
            ValidationError::ContainsNotDefGlyph(font.clone(), None, "A".into()),
        ),
    ] {
        let mut document = document(config, &[], false, true);
        let mut page = document.start_page();
        let mut surface = page.surface();
        surface.set_stroke(Some(Stroke::default()));
        let id = surface.start_tagged(ContentTag::Span(SpanTag::empty()));
        surface.draw_glyphs(
            Point::from_xy(20.0, 50.0),
            &[KrillaGlyph::new(
                glyph_id,
                1.0,
                0.0,
                0.0,
                0.0,
                0..text.len(),
                None,
            )],
            font.clone(),
            text,
            24.0,
            false,
        );
        surface.end_tagged();
        surface.finish();
        page.finish();
        let mut tree = TagTree::new();
        tree.push(id);
        document.set_tag_tree(tree);
        assert_eq!(crate::validation_errors(document.finish()), vec![expected]);
    }
}

#[test]
fn restricted_font_explicit_outlines_unchanged() {
    let font = font_with_fs_type(&crate::NOTO_SANS, Some(2));
    let render = |convert| {
        let mut document = Document::new_with(SerializeSettings {
            convert_restricted_fonts_to_type3: convert,
            ..crate::settings_1()
        });
        let mut page = document.start_page();
        let mut surface = page.surface();
        surface.draw_text(
            Point::from_xy(20.0, 50.0),
            font.clone(),
            24.0,
            "Ag",
            true,
            TextDirection::Auto,
        );
        surface.finish();
        page.finish();
        document.finish().unwrap()
    };
    let pdf = render(false);
    assert_eq!(pdf, render(true));
    assert!(!String::from_utf8_lossy(&pdf).contains("/FontFile"));
}
