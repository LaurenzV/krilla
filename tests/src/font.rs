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
    use krilla::text::{Font, TextDirection};
    use krilla_macros::snapshot;

    use crate::TWITTER_COLOR_EMOJI;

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

mod type3_shape {
    use krilla::geom::Point;
    use krilla::page::Page;
    use krilla::paint::{LinearGradient, SpreadMethod};
    use krilla::text::{Font, GlyphId, KrillaGlyph, Tag, TextDirection};
    use krilla::Document;
    use krilla_macros::snapshot;

    use crate::{
        blue_fill, blue_stroke, red_fill, settings_1, stops_with_2_solid_1, LATIN_MODERN_ROMAN,
        NOTO_SANS, NOTO_SANS_VAR, TWITTER_COLOR_EMOJI,
    };

    fn shape_font(data: &crate::Data) -> Font {
        Font::new(data.clone(), 0)
            .unwrap()
            .with_type3_shape_glyphs(true)
    }

    fn draw(page: &mut Page, font: Font, text: &str) {
        let mut surface = page.surface();
        surface.draw_text(
            Point::from_xy(0.0, 50.0),
            font,
            16.0,
            text,
            false,
            TextDirection::Auto,
        );
    }

    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_ttf(page: &mut Page) {
        draw(page, shape_font(&NOTO_SANS), "A line of text.");
    }

    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_cff(page: &mut Page) {
        draw(page, shape_font(&LATIN_MODERN_ROMAN), "A line of text.");
    }

    // The same font data can be used as a CID font and as a Type 3 font
    // in the same document.
    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_on_and_off(page: &mut Page) {
        let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
        assert!(!font.type3_shape_glyphs());
        let shape_font = font.with_type3_shape_glyphs(true);
        assert!(shape_font.type3_shape_glyphs());
        assert_ne!(font, shape_font);
        assert_eq!(font, shape_font.with_type3_shape_glyphs(false));

        let mut surface = page.surface();
        for (y, font) in [(30.0, font), (60.0, shape_font)] {
            surface.draw_text(
                Point::from_xy(0.0, y),
                font,
                16.0,
                "Hi!",
                false,
                TextDirection::Auto,
            );
        }
    }

    // Shape glyphs are painted with the active fill, so the same glyph is only
    // written once, regardless of the paint. The stroke is drawn as paths, since
    // the text rendering mode has no effect on Type 3 fonts.
    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_fill_and_stroke(page: &mut Page) {
        let font = shape_font(&NOTO_SANS);
        let mut surface = page.surface();
        let draw = |surface: &mut krilla::surface::Surface, y: f32| {
            surface.draw_text(
                Point::from_xy(0.0, y),
                font.clone(),
                16.0,
                "Hi",
                false,
                TextDirection::Auto,
            );
        };

        // Fill only, default paint.
        draw(&mut surface, 20.0);

        // Fill only, solid color.
        surface.set_fill(Some(red_fill(1.0)));
        draw(&mut surface, 40.0);

        // Fill only, gradient.
        surface.set_fill(Some(krilla::paint::Fill {
            paint: LinearGradient {
                x1: 0.0,
                y1: 0.0,
                x2: 20.0,
                y2: 0.0,
                transform: Default::default(),
                spread_method: SpreadMethod::Pad,
                stops: stops_with_2_solid_1(),
                anti_alias: false,
            }
            .into(),
            ..Default::default()
        }));
        draw(&mut surface, 60.0);

        // Fill and stroke.
        surface.set_fill(Some(blue_fill(1.0)));
        surface.set_stroke(Some(blue_stroke(1.0)));
        draw(&mut surface, 80.0);

        // Stroke only.
        surface.set_fill(None);
        draw(&mut surface, 100.0);
    }

    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_variable(page: &mut Page) {
        let font = Font::new_variable(NOTO_SANS_VAR.clone(), 0, &[(Tag::new(b"wght"), 900.0)])
            .unwrap()
            .with_type3_shape_glyphs(true);
        draw(page, font, "Hi");
    }

    // Color glyphs are not affected and share the Type 3 font with the shape glyphs.
    // A glyph without an outline (here `.notdef`) gets an empty glyph procedure.
    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_with_color_glyphs(page: &mut Page) {
        draw(page, shape_font(&TWITTER_COLOR_EMOJI), "H😄");
    }

    #[test]
    fn font_type3_shape_glyphs_more_than_256_glyphs() {
        let count_fonts = |font: Font| {
            let mut document = Document::new_with(settings_1());
            let mut page = document.start_page();
            let mut surface = page.surface();

            let glyphs = (1..=300)
                .map(|n| KrillaGlyph::new(GlyphId::new(n), 0.5, 0.0, 0.0, 0.0, 0..1, None))
                .collect::<Vec<_>>();
            for row in glyphs.chunks(30) {
                surface.draw_glyphs(
                    Point::from_xy(0.0, 50.0),
                    row,
                    font.clone(),
                    "A",
                    10.0,
                    false,
                );
            }

            surface.finish();
            page.finish();
            let pdf = document.finish().unwrap();
            let pdf = String::from_utf8_lossy(&pdf);

            (
                pdf.matches("/Subtype /Type3").count(),
                pdf.matches("/Subtype /Type0").count(),
                pdf.matches(" d1\n").count(),
            )
        };

        let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
        assert_eq!(count_fonts(font.clone()), (0, 1, 0));
        // 256 glyphs in the first font, 44 in the second one.
        assert_eq!(count_fonts(font.with_type3_shape_glyphs(true)), (2, 0, 300));
    }
}
