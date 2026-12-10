mod restricted_conversion;

mod bitmap {
    use krilla::color::rgb;
    use krilla::geom::{PathBuilder, Point, Rect};
    use krilla::num::NormalizedF32;
    use krilla::page::PageSettings;
    use krilla::paint::Fill;
    use krilla::text::{Font, GlyphId, KrillaGlyph};
    use krilla::Document;
    use krilla_macros::visreg;

    use crate::{all_glyphs_to_pdf, Data, FONT_PATH, NOTO_COLOR_EMOJI_CBDT};

    #[visreg(document)]
    fn font_sbix_grid_glyf(document: &mut Document) {
        draw_sbix_grid(document, "sbix.ttf");
    }

    #[visreg(document)]
    fn font_sbix_grid_cff(document: &mut Document) {
        draw_sbix_grid(document, "sbix.otf");
    }

    fn draw_sbix_grid(document: &mut Document, font_file: &str) {
        let font_data: Data = std::fs::read(FONT_PATH.join(font_file)).unwrap().into();
        let font = Font::new(font_data, 0).unwrap();
        let mut page = document.start_page_with(PageSettings::from_wh(288.0, 240.0).unwrap());
        let mut surface = page.surface();

        let mut grid = PathBuilder::new();
        for column in 0..=6 {
            let x = (column as f32 * 48.0).min(287.0);
            grid.push_rect(Rect::from_xywh(x, 0.0, 1.0, 240.0).unwrap());
        }
        for row in 0..=5 {
            let y = (row as f32 * 48.0).min(239.0);
            grid.push_rect(Rect::from_xywh(0.0, y, 288.0, 1.0).unwrap());
        }
        surface.set_fill(Some(Fill {
            paint: rgb::Color::new(219, 226, 237).into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&grid.finish().unwrap());

        surface.set_fill(Some(Fill::default()));
        for i in 0..28 {
            let glyph = KrillaGlyph::new(GlyphId::new(i + 2), 0.0, 0.0, 0.0, 0.0, 0..0, None);
            surface.draw_glyphs(
                Point::from_xy((i % 6) as f32 * 48.0 - 34.0, (i / 6) as f32 * 48.0 + 106.0),
                &[glyph],
                font.clone(),
                "",
                64.0,
                false,
            );
        }
    }

    #[visreg(document, all)]
    fn font_noto_color_emoji_cbdt(document: &mut Document) {
        let font_data = NOTO_COLOR_EMOJI_CBDT.clone();
        all_glyphs_to_pdf(font_data, None, false, document);
    }

    #[cfg(target_os = "macos")]
    #[visreg(document, all)]
    fn font_apple_color_emoji(document: &mut Document) {
        let font_data: crate::Data = std::fs::read("/System/Library/Fonts/Apple Color Emoji.ttc")
            .unwrap()
            .into();
        all_glyphs_to_pdf(font_data, None, false, document);
    }
}

mod colr {
    use krilla::color::rgb;
    use krilla::geom::Point;
    use krilla::num::NormalizedF32;
    use krilla::page::PageSettings;
    use krilla::paint::Stroke;
    use krilla::surface::Surface;
    use krilla::text::TextDirection;
    use krilla::text::{Font, GlyphId, KrillaGlyph, Palette};
    use krilla::Document;
    use krilla_macros::visreg;
    use skrifa::raw::TableProvider;
    use skrifa::{FontRef, MetadataProvider};

    use crate::{
        all_glyphs_to_pdf, blue_stroke, purple_fill, COLR_EXTRA, COLR_TEST_GLYPHS,
        NOTO_COLOR_EMOJI_COLR,
    };

    #[visreg(document)]
    fn font_colr_test_glyphs(document: &mut Document) {
        let font_data = COLR_TEST_GLYPHS.clone();

        let glyphs = (0..=220)
            .map(|n| (GlyphId::new(n), "".to_string()))
            .collect::<Vec<_>>();

        all_glyphs_to_pdf(font_data, Some(glyphs), false, document);
    }

    #[visreg(document)]
    fn font_colr_extra(document: &mut Document) {
        let font_data = COLR_EXTRA.clone();
        let font_ref = FontRef::new(font_data.as_ref()).unwrap();
        let color_glyphs = font_ref.color_glyphs();
        let glyphs = (0..font_ref.maxp().unwrap().num_glyphs())
            .filter(|id| {
                color_glyphs
                    .get(skrifa::GlyphId::new(u32::from(*id)))
                    .is_some()
            })
            .map(|id| (GlyphId::new(u32::from(id)), String::new()))
            .collect();

        all_glyphs_to_pdf(font_data, Some(glyphs), false, document);
    }

    #[visreg(width = 200, height = 70)]
    fn font_palette(surface: &mut Surface) {
        let font = Font::new(COLR_EXTRA.clone(), 0).unwrap();
        let glyph = KrillaGlyph::new(GlyphId::new(1), 0.0, 0.0, 0.0, 0.0, 0..0, None);
        let glyphs = [glyph];

        let purple = rgb::Color::new(128, 0, 128);
        let half = NormalizedF32::new(0.5).unwrap();
        let overrides = [
            (1, rgb::Color::black(), NormalizedF32::ONE),
            (1, purple, half),
        ];

        let cases = [
            (Palette::new(0), false),
            (Palette::new(1), false),
            (Palette::new(1), true),
            (Palette::new_with_overrides(1, &overrides), false),
        ];
        for (i, (palette, outlined)) in cases.into_iter().enumerate() {
            surface.set_font_palette(Some(palette));
            surface.draw_glyphs(
                Point::from_xy(i as f32 * 50.0, 50.0),
                &glyphs,
                font.clone(),
                "",
                40.0,
                outlined,
            );
        }
    }

    #[visreg(width = 187, height = 158)]
    fn font_colr_context_color(surface: &mut Surface) {
        let font_data = COLR_TEST_GLYPHS.clone();
        let font = Font::new(font_data, 0).unwrap();

        let text = [
            0xf0b00, 0xf0b01, 0xf0b02, 0xf0b03, 0xf0b04, 0xf0b05, 0xf0b06, 0xf0b07,
        ]
        .into_iter()
        .map(|n| char::from_u32(n).unwrap().to_string())
        .collect::<Vec<_>>()
        .join(" ");

        surface.draw_text(
            Point::from_xy(2.0, 18.0),
            font.clone(),
            15.0,
            &text,
            false,
            TextDirection::Auto,
        );

        surface.set_fill(Some(purple_fill(1.0)));
        surface.draw_text(
            Point::from_xy(2.0, 38.0),
            font.clone(),
            15.0,
            &text,
            false,
            TextDirection::Auto,
        );

        surface.draw_text(
            Point::from_xy(2.0, 58.0),
            font.clone(),
            15.0,
            &text,
            true,
            TextDirection::Auto,
        );

        surface.set_fill(None);
        surface.set_stroke(Some(Stroke::default()));
        surface.draw_text(
            Point::from_xy(2.0, 118.0),
            font.clone(),
            15.0,
            &text,
            false,
            TextDirection::Auto,
        );

        // Since it a COLR glyph, it will still be filled, but the color should be taken from
        // the stroke.
        surface.set_stroke(Some(blue_stroke(1.0)));
        surface.draw_text(
            Point::from_xy(2.0, 138.0),
            font.clone(),
            15.0,
            &text,
            false,
            TextDirection::Auto,
        );

        surface.draw_text(
            Point::from_xy(2.0, 158.0),
            font.clone(),
            15.0,
            &text,
            true,
            TextDirection::Auto,
        );
    }

    // We don't run on pdf.js because it leads to a high pixel difference in CI
    // for some reason.
    #[visreg(document, pdfium, mupdf, pdfbox, ghostscript, poppler, quartz)]
    fn font_noto_color_emoji_colr(document: &mut Document) {
        let font_data = NOTO_COLOR_EMOJI_COLR.clone();
        all_glyphs_to_pdf(font_data, None, false, document);
    }

    #[visreg(document)]
    fn font_noto_color_emoji_composite_modes(document: &mut Document) {
        let font = Font::new(NOTO_COLOR_EMOJI_COLR.clone(), 0).unwrap();
        let emojis = include_str!("../../assets/emojis_colr_composite.txt");
        let emojis = emojis.split_whitespace().collect::<Vec<_>>();

        let cell_size = 40.0;
        let num_cols = 10;
        let height = (emojis.len() as f32 / num_cols as f32).ceil() * cell_size;

        let mut page = document.start_page_with(PageSettings::from_wh(400.0, height).unwrap());
        let mut surface = page.surface();

        for (i, emoji) in emojis.iter().enumerate() {
            let col = i % num_cols;
            let row = i / num_cols;

            surface.draw_text(
                Point::from_xy(col as f32 * cell_size, row as f32 * cell_size + 34.0),
                font.clone(),
                32.0,
                emoji,
                false,
                TextDirection::Auto,
            );
        }
    }
}

mod svg {
    use krilla::geom::{PathBuilder, Point, Rect};
    use krilla::page::PageSettings;
    use krilla::surface::Surface;
    use krilla::text::{Font, GlyphId, KrillaGlyph, TextDirection};
    use krilla::Document;
    use krilla_macros::visreg;

    use crate::{
        all_glyphs_to_pdf, purple_fill, red_fill, red_stroke, EMOJI_ONE, NOTO_COLOR_EMOJI_SVG,
        SVG_EXTRA, TWITTER_COLOR_EMOJI,
    };

    #[visreg(document)]
    fn font_svg_preserves_paint(document: &mut Document) {
        let font = Font::new(SVG_EXTRA.clone(), 0).unwrap();
        let mut page = document.start_page_with(PageSettings::from_wh(130.0, 60.0).unwrap());
        let mut surface = page.surface();
        surface.set_fill(Some(purple_fill(1.0)));
        surface.set_stroke(Some(red_stroke(1.0, 2.0)));

        let mut before = PathBuilder::new();
        before.push_rect(Rect::from_xywh(10.0, 15.0, 25.0, 30.0).unwrap());
        surface.draw_path(&before.finish().unwrap());

        surface.draw_glyphs(
            Point::from_xy(55.0, 45.0),
            &[KrillaGlyph::new(
                GlyphId::new(2),
                0.0,
                0.0,
                0.0,
                0.0,
                0..0,
                None,
            )],
            font,
            "",
            40.0,
            true,
        );

        let mut after = PathBuilder::new();
        after.push_rect(Rect::from_xywh(95.0, 15.0, 25.0, 30.0).unwrap());
        surface.draw_path(&after.finish().unwrap());
    }

    #[visreg(document, all)]
    fn font_twitter_color_emoji(document: &mut Document) {
        let font_data = TWITTER_COLOR_EMOJI.clone();
        all_glyphs_to_pdf(font_data, None, false, document);
    }

    #[visreg(document)]
    fn font_emoji_one(document: &mut Document) {
        let font_data = EMOJI_ONE.clone();
        all_glyphs_to_pdf(font_data, None, false, document);
    }

    #[visreg(document, all)]
    fn font_noto_color_emoji_svg(document: &mut Document) {
        let font_data = NOTO_COLOR_EMOJI_SVG.clone();
        all_glyphs_to_pdf(font_data, None, false, document);
    }

    #[visreg(width = 44, height = 28)]
    fn font_svg_extra(surface: &mut Surface) {
        let font_data = SVG_EXTRA.clone();
        let font = Font::new(font_data, 0).unwrap();

        surface.set_fill(Some(purple_fill(1.0)));
        surface.draw_text(
            Point::from_xy(1.0, 23.0),
            font.clone(),
            30.0,
            "😀",
            false,
            TextDirection::Auto,
        );

        surface.set_fill(Some(red_fill(1.0)));
        surface.draw_text(
            Point::from_xy(31.0, 23.0),
            font.clone(),
            30.0,
            "😀",
            false,
            TextDirection::Auto,
        );
    }
}

mod cid {
    use krilla::geom::Point;
    use krilla::page::Page;
    use krilla::surface::Surface;
    use krilla::text::{Font, TextDirection};
    use krilla_macros::{snapshot, visreg};

    use crate::{
        ASSETS_PATH, DEJAVU_SANS_MONO, FONT_PATH, LATIN_MODERN_ROMAN, NEW_CM_MATH, NOTO_SANS,
        NOTO_SANS_ARABIC,
    };

    #[visreg(all, width = 171, height = 33)]
    fn font_ttf_simple_text(surface: &mut Surface) {
        let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
        surface.draw_text(
            Point::from_xy(1.0, 29.0),
            font,
            32.0,
            "hello world",
            false,
            TextDirection::Auto,
        );
    }

    #[visreg(all, width = 161, height = 30)]
    fn font_cff_simple_text(surface: &mut Surface) {
        let font = Font::new(LATIN_MODERN_ROMAN.clone(), 0).unwrap();
        surface.draw_text(
            Point::from_xy(3.0, 26.0),
            font,
            32.0,
            "hello world",
            false,
            TextDirection::Auto,
        );
    }

    #[visreg(all, width = 159, height = 43)]
    fn font_arabic_simple_text(surface: &mut Surface) {
        let font = Font::new(NOTO_SANS_ARABIC.clone(), 0).unwrap();
        surface.draw_text(
            Point::from_xy(3.0, 26.0),
            font,
            32.0,
            "مرحبا بالعالم",
            false,
            TextDirection::Auto,
        );
    }

    #[cfg(target_os = "macos")]
    #[visreg(width = 176, height = 78)]
    fn font_ttc(surface: &mut Surface) {
        let font_data: crate::Data = std::fs::read("/System/Library/Fonts/Supplemental/Songti.ttc")
            .unwrap()
            .into();
        let font_1 = Font::new(font_data.clone(), 0).unwrap();
        let font_2 = Font::new(font_data.clone(), 3).unwrap();
        let font_3 = Font::new(font_data, 6).unwrap();

        surface.draw_text(
            Point::from_xy(4.0, 21.0),
            font_1.clone(),
            20.0,
            "这是一段测试文字。",
            false,
            TextDirection::Auto,
        );
        surface.draw_text(
            Point::from_xy(4.0, 46.0),
            font_2.clone(),
            20.0,
            "这是一段测试文字。",
            false,
            TextDirection::Auto,
        );
        surface.draw_text(
            Point::from_xy(4.0, 71.0),
            font_3.clone(),
            20.0,
            "这是一段测试文字。",
            false,
            TextDirection::Auto,
        );
    }

    // See https://github.com/typst/typst/issues/6185. On the one hand, we were not using
    // the typographic ascender/descender if available, and on the other hand we were
    // calculating the font bbox wrongly.
    #[snapshot]
    fn font_wrong_metrics(page: &mut Page) {
        let mut surface = page.surface();

        let font_data: crate::Data = std::fs::read(FONT_PATH.join("NotoSerifSC_subset1.ttf"))
            .unwrap()
            .into();
        let font = Font::new(font_data.clone(), 0).unwrap();

        surface.draw_text(
            Point::from_xy(0.0, 25.0),
            font.clone(),
            25.0,
            "智",
            false,
            TextDirection::Auto,
        );
    }

    // Follow-up to https://github.com/typst/typst/issues/6185, we also forgot to convert the
    // font bbox to font units.
    #[snapshot]
    fn font_wrong_metrics_2(page: &mut Page) {
        let mut surface = page.surface();

        let font_data = DEJAVU_SANS_MONO.clone();
        let font = Font::new(font_data.clone(), 0).unwrap();

        surface.draw_text(
            Point::from_xy(0.0, 25.0),
            font.clone(),
            25.0,
            "H",
            false,
            TextDirection::Auto,
        );
    }

    // See https://github.com/typst/typst/issues/6671.
    #[snapshot]
    fn font_wrong_metrics_3(page: &mut Page) {
        let mut surface = page.surface();

        let font_data = NEW_CM_MATH.clone();
        let font = Font::new(font_data.clone(), 0).unwrap();

        surface.draw_text(
            Point::from_xy(0.0, 50.0),
            font.clone(),
            25.0,
            "a + b = c",
            false,
            TextDirection::Auto,
        );
    }
}

mod type3 {
    use krilla::geom::Point;
    use krilla::page::Page;
    use krilla::surface::Surface;
    use krilla::text::{Font, TextDirection};
    use krilla_macros::snapshot;

    use crate::TWITTER_COLOR_EMOJI;

    fn draw_outline_colors(surface: &mut Surface, font: Font, outlined: bool) {
        use krilla::color::{cmyk, luma, rgb, separation, Color};
        use krilla::num::NormalizedF32;
        use krilla::paint::Fill;
        let spot = separation::Color::new(
            255,
            separation::SeparationSpace::new(
                separation::SeparationColorant::Custom("Test green".into()),
                rgb::Color::new(0, 180, 0).into(),
            ),
        );
        let colors: [Color; 6] = [
            rgb::Color::new(0, 0, 255).into(),
            rgb::Color::new(255, 0, 0).into(),
            luma::Color::new(128).into(),
            cmyk::Color::new(255, 0, 0, 0).into(),
            spot.into(),
            rgb::Color::new(0, 0, 255).into(),
        ];
        for (index, color) in colors.into_iter().enumerate() {
            surface.set_fill(Some(Fill {
                paint: color.into(),
                opacity: if index == 5 {
                    NormalizedF32::new(0.5).unwrap()
                } else {
                    NormalizedF32::ONE
                },
                ..Default::default()
            }));
            // Repeat a glyph across colors and include an empty outline (space).
            surface.draw_text(
                Point::from_xy(20.0, 50.0 + index as f32 * 50.0),
                font.clone(),
                36.0,
                "Ag Ag",
                outlined,
                TextDirection::Auto,
            );
        }
    }

    fn outline_document(font: Font, outlined: bool) -> Vec<u8> {
        let mut document = krilla::Document::new_with(crate::settings_restricted_type3());
        let mut page = document.start_page();
        let mut surface = page.surface();
        draw_outline_colors(&mut surface, font, outlined);
        surface.finish();
        page.finish();
        document.finish().unwrap()
    }

    fn assert_outline_font(pdf: &[u8]) {
        let pdf = std::str::from_utf8(pdf).unwrap();
        assert!(pdf.contains("/Subtype /Type3"));
        assert!(pdf.contains("/ToUnicode"));
        assert!(
            pdf.contains("/LastChar 2"),
            "glyphs should be reused across colors"
        );
        assert!(pdf.contains(" d1\n"));
        assert!(!pdf.contains("/FontFile"));
        assert!(!pdf.contains("/CIDFont"));
        assert!(!pdf.contains(" d0\n"));
        assert!(pdf.contains("0 0 1 rg"));
        assert!(pdf.contains("1 0 0 rg"));
        assert!(pdf.contains("1 0 0 0 k"));
        assert!(pdf.contains("/Separation /Test#20green"));
    }

    #[test]
    fn font_type3_outline_ttf() {
        let font = font_with_fs_type(&crate::NOTO_SANS, Some(2));
        let pdf = outline_document(font.clone(), false);
        assert_outline_font(&pdf);
        if crate::STORE.is_some() {
            crate::write_snapshot_to_store(
                "font_type3_outline_ttf_paths",
                &outline_document(font, true),
            );
        }
        crate::check_snapshot("font_type3_outline_ttf", &pdf, true);
    }

    #[test]
    fn font_type3_outline_cff() {
        let font = font_with_fs_type(&crate::LATIN_MODERN_ROMAN, Some(2));
        let pdf = outline_document(font.clone(), false);
        assert_outline_font(&pdf);
        if crate::STORE.is_some() {
            crate::write_snapshot_to_store(
                "font_type3_outline_cff_paths",
                &outline_document(font, true),
            );
        }
        crate::check_snapshot("font_type3_outline_cff", &pdf, true);
    }

    #[test]
    fn font_type3_outline_variable() {
        use krilla::text::Tag;
        for data in [crate::NOTO_SANS_VAR.clone(), crate::CANTARELL_VAR.clone()] {
            let data = data_with_fs_type(&data, Some(2));
            let font = Font::new_variable(data, 0, &[(Tag::new(b"wght"), 700.0)]).unwrap();
            assert_outline_font(&outline_document(font, false));
        }
    }

    #[test]
    fn font_type3_mixed_embedding() {
        use krilla::Document;

        for data in [crate::NOTO_SANS.clone(), crate::LATIN_MODERN_ROMAN.clone()] {
            let normal = font_with_fs_type(&data, Some(0));
            let type3 = font_with_fs_type(&data, Some(2));
            assert_ne!(normal, type3);
            assert_eq!(type3, type3.clone());

            // Register each mode first in turn to check that the document applies
            // conversion only to its restricted fonts.
            for fonts in [
                [normal.clone(), type3.clone()],
                [type3.clone(), normal.clone()],
            ] {
                let mut document = Document::new_with(crate::settings_restricted_type3());
                let mut page = document.start_page();
                let mut surface = page.surface();
                surface.set_fill(Some(crate::blue_fill(1.0)));
                for (index, font) in fonts.into_iter().cycle().take(4).enumerate() {
                    surface.draw_text(
                        Point::from_xy(20.0, 50.0 + index as f32 * 50.0),
                        font,
                        36.0,
                        "Ag Ag",
                        false,
                        TextDirection::Auto,
                    );
                }
                surface.finish();
                page.finish();
                let pdf = document.finish().unwrap();
                let pdf = std::str::from_utf8(&pdf).unwrap();
                assert_eq!(pdf.matches("/Subtype /Type3").count(), 1);
                assert_eq!(pdf.matches("/Subtype /Type0").count(), 1);
                assert_eq!(pdf.matches("/FontFile").count(), 1);
                assert!(pdf.contains(" d1\n"));
            }
        }
    }

    // Modify only in-memory copies of the test fonts, keeping their checksums
    // valid so fonts with different permissions also have distinct identities.
    pub(super) fn font_with_fs_type(data: &krilla::Data, fs_type: Option<u16>) -> Font {
        Font::new(data_with_fs_type(data, fs_type), 0).unwrap()
    }

    fn data_with_fs_type(data: &krilla::Data, fs_type: Option<u16>) -> krilla::Data {
        fn checksum(data: &[u8]) -> u32 {
            data.chunks(4).fold(0u32, |sum, chunk| {
                let mut bytes = [0; 4];
                bytes[..chunk.len()].copy_from_slice(chunk);
                sum.wrapping_add(u32::from_be_bytes(bytes))
            })
        }

        let font = skrifa::FontRef::new(data.as_ref()).unwrap();
        let records = font.table_directory().table_records();
        let (index, os2) = records
            .iter()
            .enumerate()
            .find(|(_, record)| record.tag() == skrifa::Tag::new(b"OS/2"))
            .unwrap();
        let head = records
            .iter()
            .find(|record| record.tag() == skrifa::Tag::new(b"head"))
            .unwrap();
        let head_offset = head.offset() as usize;
        let offset = os2.offset() as usize;
        let length = os2.length() as usize;
        let record_offset = 12 + index * 16;
        let mut bytes = data.as_ref().to_vec();
        if let Some(fs_type) = fs_type {
            bytes[offset + 8..offset + 10].copy_from_slice(&fs_type.to_be_bytes());
            let sum = checksum(&bytes[offset..offset + length]);
            bytes[record_offset + 4..record_offset + 8].copy_from_slice(&sum.to_be_bytes());
        } else {
            // Hide OS/2 under an unknown tag while retaining table order.
            bytes[record_offset..record_offset + 4].copy_from_slice(b"OS/3");
        }
        bytes[head_offset + 8..head_offset + 12].fill(0);
        let adjustment = 0xB1B0_AFBAu32.wrapping_sub(checksum(&bytes));
        bytes[head_offset + 8..head_offset + 12].copy_from_slice(&adjustment.to_be_bytes());
        bytes.into()
    }

    #[test]
    fn font_type3_if_restricted_flags() {
        for data in [&*crate::NOTO_SANS, &*crate::LATIN_MODERN_ROMAN] {
            for (flags, restricted) in [
                (Some(0), false),
                (Some(2), true),
                (Some(4), false),
                (Some(8), false),
                (Some(6), false),
                (Some(10), false),
                (Some(14), false),
                (Some(0x102), true),
                (Some(0x202), true),
                (Some(0x100), false),
                (Some(0x200), false),
                (None, false),
            ] {
                let font = font_with_fs_type(data, flags);
                let conditional = font.clone();
                let pdf = outline_document(conditional, false);
                if restricted {
                    assert_outline_font(&pdf);
                } else {
                    let pdf = std::str::from_utf8(&pdf).unwrap();
                    assert!(pdf.contains("/FontFile"), "{flags:?}");
                    assert!(!pdf.contains("/Subtype /Type3"), "{flags:?}");
                }
            }
        }
    }

    #[test]
    fn font_type3_if_restricted_validation() {
        use krilla::configure::ValidationError;
        use krilla::Document;

        let document = |fonts: &[Font], convert| {
            let mut document = Document::new_with(krilla::SerializeSettings {
                convert_restricted_fonts_to_type3: convert,
                ..crate::settings_19()
            });
            document.set_metadata(crate::metadata_1());
            let mut page = document.start_page();
            let mut surface = page.surface();
            surface.set_fill(Some(crate::blue_fill(1.0)));
            for (index, font) in fonts.iter().enumerate() {
                surface.draw_text(
                    Point::from_xy(20.0, 50.0 + index as f32 * 50.0),
                    font.clone(),
                    36.0,
                    "Ag Ag",
                    false,
                    TextDirection::Auto,
                );
            }
            surface.finish();
            page.finish();
            document
        };

        for data in [&*crate::NOTO_SANS, &*crate::LATIN_MODERN_ROMAN] {
            let restricted = font_with_fs_type(data, Some(2));
            assert_eq!(
                crate::validation_errors(document(&[restricted.clone()], false).finish()),
                vec![ValidationError::RestrictedLicense(restricted.clone())],
            );
            let conditional = restricted;
            let pdf = document(&[conditional.clone()], true).finish().unwrap();
            let pdf = String::from_utf8_lossy(&pdf);
            assert!(pdf.contains("/Subtype /Type3"));
            assert!(!pdf.contains("/FontFile"));

            let unrestricted = font_with_fs_type(data, Some(0));
            for fonts in [
                [conditional.clone(), unrestricted.clone()],
                [unrestricted, conditional],
            ] {
                let pdf = document(&fonts, true).finish().unwrap();
                let pdf = String::from_utf8_lossy(&pdf);
                assert_eq!(pdf.matches("/Subtype /Type3").count(), 1);
                assert_eq!(pdf.matches("/Subtype /Type0").count(), 1);
                assert_eq!(pdf.matches("/FontFile").count(), 1);
            }
        }
    }

    fn draw_complex_paints(surface: &mut Surface, outlined: bool) {
        use krilla::paint::{Fill, LinearGradient, Pattern, Stroke};
        let font = font_with_fs_type(&crate::NOTO_SANS, Some(2));
        for index in 0..3 {
            surface.set_fill(if index == 2 {
                None
            } else {
                Some(Fill {
                    paint: LinearGradient {
                        x1: 0.0,
                        y1: 0.0,
                        x2: 100.0,
                        y2: 0.0,
                        transform: Default::default(),
                        spread_method: Default::default(),
                        stops: crate::stops_with_3_solid_1(),
                        anti_alias: false,
                    }
                    .into(),
                    ..Default::default()
                })
            });
            surface.set_stroke((index != 0).then(|| Stroke {
                width: 2.0,
                ..Default::default()
            }));
            surface.draw_text(
                Point::from_xy(20.0, 50.0 + index as f32 * 50.0),
                font.clone(),
                36.0,
                "Ag",
                outlined,
                TextDirection::Auto,
            );
        }
        let pattern_stream = crate::basic_pattern_stream(surface.stream_builder());
        surface.set_stroke(None);
        surface.set_fill(Some(Fill {
            paint: Pattern {
                stream: pattern_stream,
                transform: Default::default(),
                width: 20.0,
                height: 20.0,
            }
            .into(),
            ..Default::default()
        }));
        surface.draw_text(
            Point::from_xy(20.0, 200.0),
            font,
            36.0,
            "Ag",
            outlined,
            TextDirection::Auto,
        );
    }

    #[test]
    fn font_type3_outline_complex_paints() {
        let render = |convert, outlined| {
            let mut document = krilla::Document::new_with(krilla::SerializeSettings {
                convert_restricted_fonts_to_type3: convert,
                ..crate::settings_1()
            });
            let mut page = document.start_page();
            let mut surface = page.surface();
            draw_complex_paints(&mut surface, outlined);
            surface.finish();
            page.finish();
            document.finish().unwrap()
        };
        let automatic = render(true, false);
        let explicit = render(false, true);
        let automatic_text = std::str::from_utf8(&automatic).unwrap();
        assert_eq!(automatic_text.matches("/ActualText (Ag)").count(), 4);
        assert!(!automatic_text.contains("/FontFile"));
        // Only the replacement-text wrappers should differ in the content streams.
        let streams = |pdf: &[u8]| {
            let text = std::str::from_utf8(pdf).unwrap();
            text.split("\nstream\n")
                .skip(1)
                .map(|stream| {
                    stream
                        .split("\nendstream")
                        .next()
                        .unwrap()
                        .lines()
                        .filter(|line| {
                            !line.contains("/ActualText")
                                && !line.contains("/Span <<")
                                && !line.contains(">> BDC")
                                && line.trim() != "EMC"
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .collect::<Vec<_>>()
        };
        let automatic_streams = streams(&automatic);
        assert!(!automatic_streams.is_empty());
        assert_eq!(automatic_streams, streams(&explicit));
        if crate::STORE.is_some() {
            crate::write_snapshot_to_store("font_type3_complex_paints", &automatic);
            crate::write_snapshot_to_store("font_type3_complex_paints_paths", &explicit);
        }
    }

    #[snapshot(settings_1)]
    fn font_type3_color_glyphs(page: &mut Page) {
        let font = Font::new(TWITTER_COLOR_EMOJI.clone(), 0).unwrap();
        let mut surface = page.surface();

        surface.draw_text(
            Point::from_xy(0.0, 25.0),
            font.clone(),
            25.0,
            "😀😃",
            false,
            TextDirection::Auto,
        );
    }

    #[snapshot(settings_17)]
    fn font_type3_pdf_14(page: &mut Page) {
        let font = Font::new(TWITTER_COLOR_EMOJI.clone(), 0).unwrap();
        let mut surface = page.surface();

        surface.draw_text(
            Point::from_xy(0.0, 25.0),
            font.clone(),
            25.0,
            "😀",
            false,
            TextDirection::Auto,
        );
    }

    #[snapshot]
    fn font_type3_with_not_def(page: &mut Page) {
        let mut surface = page.surface();

        surface.draw_text(
            Point::from_xy(0.0, 100.0),
            Font::new(TWITTER_COLOR_EMOJI.clone(), 0).unwrap(),
            32.0,
            "H😄",
            false,
            TextDirection::Auto,
        );
    }
}
