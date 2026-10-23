use krilla::geom::Point;
use krilla::num::NormalizedF32;
use krilla::page::{Page, PageSettings};
use krilla::paint::{Fill, LinearGradient, Paint, SpreadMethod, Stroke};
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph, Tag, TextDirection};
use krilla::{Data, Document};
use krilla_macros::{snapshot, visreg};

use crate::{
    blue_fill, blue_stroke, red_fill, red_stroke, stops_with_3_solid_1, CANTARELL_VAR,
    LATIN_MODERN_ROMAN, LIBERTINUS_SERIF, NOTO_COLOR_EMOJI_COLR, NOTO_SANS, NOTO_SANS_ARABIC,
    NOTO_SANS_CJK, NOTO_SANS_DEVANAGARI, NOTO_SANS_VAR, TWITTER_COLOR_EMOJI,
};

fn text_gradient(spread_method: SpreadMethod) -> LinearGradient {
    LinearGradient {
        x1: 50.0,
        y1: 0.0,
        x2: 150.0,
        y2: 0.0,
        transform: Default::default(),
        spread_method,
        stops: stops_with_3_solid_1(),
        anti_alias: false,
    }
}

fn text_with_fill_impl(surface: &mut Surface, outlined: bool) {
    let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
    surface.set_fill(Some(red_fill(0.5)));
    surface.draw_text(
        Point::from_xy(2.0, 19.0),
        font.clone(),
        20.0,
        "red outlined text",
        outlined,
        TextDirection::Auto,
    );

    surface.set_fill(Some(blue_fill(0.8)));
    surface.draw_text(
        Point::from_xy(2.0, 39.0),
        font.clone(),
        20.0,
        "blue outlined text",
        outlined,
        TextDirection::Auto,
    );

    let grad_fill = Fill {
        paint: Paint::from(text_gradient(SpreadMethod::Pad)),
        ..Default::default()
    };

    surface.set_fill(Some(grad_fill));
    surface.draw_text(
        Point::from_xy(2.0, 59.0),
        font.clone(),
        20.0,
        "gradient text",
        outlined,
        TextDirection::Auto,
    );

    let noto_font = Font::new(NOTO_COLOR_EMOJI_COLR.clone(), 0).unwrap();

    surface.set_fill(Some(blue_fill(0.8)));
    surface.draw_text(
        Point::from_xy(2.0, 79.0),
        noto_font.clone(),
        20.0,
        "😄😁😆",
        outlined,
        TextDirection::Auto,
    );

    let grad_fill = Fill {
        paint: Paint::from(text_gradient(SpreadMethod::Reflect)),
        ..Default::default()
    };

    surface.set_fill(Some(grad_fill));
    surface.draw_text(
        Point::from_xy(2.0, 99.0),
        font,
        20.0,
        "longer gradient text with repeat",
        outlined,
        TextDirection::Auto,
    );
}

#[visreg(width = 305, height = 107)]
fn text_outlined_with_fill(surface: &mut Surface) {
    text_with_fill_impl(surface, true)
}

fn text_with_stroke_impl(surface: &mut Surface, outlined: bool) {
    let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
    surface.set_stroke(Some(red_stroke(0.5, 1.0)));
    surface.draw_text(
        Point::from_xy(3.0, 19.0),
        font.clone(),
        20.0,
        "red outlined text",
        outlined,
        TextDirection::Auto,
    );

    surface.set_stroke(Some(blue_stroke(0.8)));
    surface.draw_text(
        Point::from_xy(3.0, 39.0),
        font.clone(),
        20.0,
        "blue outlined text",
        outlined,
        TextDirection::Auto,
    );

    let grad_stroke = Stroke {
        paint: Paint::from(text_gradient(SpreadMethod::Pad)),
        ..Default::default()
    };

    surface.set_stroke(Some(grad_stroke));
    surface.draw_text(
        Point::from_xy(3.0, 59.0),
        font,
        20.0,
        "gradient text",
        outlined,
        TextDirection::Auto,
    );

    let font = Font::new(NOTO_COLOR_EMOJI_COLR.clone(), 0).unwrap();

    surface.set_stroke(Some(blue_stroke(0.8)));
    surface.draw_text(
        Point::from_xy(3.0, 79.0),
        font,
        20.0,
        "😄😁😆",
        outlined,
        TextDirection::Auto,
    );
}

#[visreg(width = 172, height = 86)]
fn text_outlined_with_stroke(surface: &mut Surface) {
    text_with_stroke_impl(surface, true);
}

#[visreg(width = 99, height = 123)]
fn text_zalgo(surface: &mut Surface) {
    let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
    surface.draw_text(
        Point::from_xy(3.0, 85.0),
        font,
        32.0,
        "z͈̤̭͖̉͑́a̳ͫ́̇͑̽͒ͯlͨ͗̍̀̍̔̀ģ͔̫̫̄o̗̠͔̦͆̏̓͢",
        false,
        TextDirection::Auto,
    );
}

#[visreg(width = 99, height = 123)]
fn text_zalgo_with_opacity(surface: &mut Surface) {
    let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
    surface.push_opacity(NormalizedF32::new(0.5).unwrap());
    surface.draw_text(
        Point::from_xy(3.0, 85.0),
        font,
        32.0,
        "z͈̤̭͖̉͑́a̳ͫ́̇͑̽͒ͯlͨ͗̍̀̍̔̀ģ͔̫̫̄o̗̠͔̦͆̏̓͢",
        false,
        TextDirection::Auto,
    );
    surface.pop();
}

#[visreg(width = 205, height = 26)]
fn text_direction_ltr(surface: &mut Surface) {
    let font = Font::new(NOTO_SANS_CJK.clone(), 0).unwrap();
    surface.draw_text(
        Point::from_xy(3.0, 21.0),
        font,
        20.0,
        "你好这是一段则是文字",
        false,
        TextDirection::LeftToRight,
    );
}

#[visreg(width = 205, height = 26)]
fn text_direction_rtl(surface: &mut Surface) {
    let font = Font::new(NOTO_SANS_CJK.clone(), 0).unwrap();
    surface.draw_text(
        Point::from_xy(2.0, 21.0),
        font,
        20.0,
        "你好这是一段则是文字",
        false,
        TextDirection::RightToLeft,
    );
}

#[visreg(width = 26, height = 206)]
fn text_direction_ttb(surface: &mut Surface) {
    let font = Font::new(NOTO_SANS_CJK.clone(), 0).unwrap();
    surface.draw_text(
        Point::from_xy(13.0, 3.0),
        font,
        20.0,
        "你好这是一段则是文字",
        false,
        TextDirection::TopToBottom,
    );
}

#[visreg(document)]
fn text_vertical_advance(document: &mut Document) {
    let font = Font::new(NOTO_SANS_CJK.clone(), 0).unwrap();
    let mut page = document.start_page_with(PageSettings::from_wh(100.0, 80.0).unwrap());
    let mut surface = page.surface();

    for (column, outlined) in [false, true].into_iter().enumerate() {
        surface.draw_text(
            Point::from_xy(25.0 + column as f32 * 50.0, 10.0),
            font.clone(),
            24.0,
            "你好",
            outlined,
            TextDirection::TopToBottom,
        );
    }
}

#[visreg(width = 26, height = 206)]
fn text_direction_btt(surface: &mut Surface) {
    let font = Font::new(NOTO_SANS_CJK.clone(), 0).unwrap();
    surface.draw_text(
        Point::from_xy(13.0, 3.0),
        font,
        20.0,
        "你好这是一段则是文字",
        false,
        TextDirection::BottomToTop,
    );
}

#[snapshot]
fn text_direction_auto(page: &mut Page) {
    let font = Font::new(NOTO_SANS_ARABIC.clone(), 0).unwrap();
    let mut surface = page.surface();
    surface.draw_text(
        Point::from_xy(0.0, 100.0),
        font,
        32.0,
        "مرحبا بالعالم",
        false,
        TextDirection::Auto,
    );
}

pub(crate) fn simple_text_impl(page: &mut Page, font_data: Data) {
    let mut surface = page.surface();
    surface.draw_text(
        Point::from_xy(0.0, 50.0),
        Font::new(font_data, 0).unwrap(),
        16.0,
        "A line of text.",
        false,
        TextDirection::Auto,
    );
}

#[snapshot]
fn text_simple_cff(page: &mut Page) {
    simple_text_impl(page, LATIN_MODERN_ROMAN.clone());
}

#[snapshot]
fn text_simple_ttf(page: &mut Page) {
    simple_text_impl(page, NOTO_SANS.clone());
}

#[snapshot]
fn text_complex(page: &mut Page) {
    let mut surface = page.surface();
    surface.draw_text(
        Point::from_xy(0.0, 50.0),
        Font::new(NOTO_SANS_DEVANAGARI.clone(), 0).unwrap(),
        16.0,
        "यह कुछ जटिल पाठ है.",
        false,
        TextDirection::Auto,
    );
}

#[snapshot]
fn text_complex_2(page: &mut Page) {
    let mut surface = page.surface();
    surface.draw_text(
        Point::from_xy(0.0, 50.0),
        Font::new(NOTO_SANS_DEVANAGARI.clone(), 0).unwrap(),
        16.0,
        "यु॒धा नर॑ ऋ॒ष्वा",
        false,
        TextDirection::Auto,
    );
}

#[snapshot]
fn text_complex_3(page: &mut Page) {
    let mut surface = page.surface();
    surface.draw_text(
        Point::from_xy(0.0, 50.0),
        Font::new(NOTO_SANS_DEVANAGARI.clone(), 0).unwrap(),
        12.0,
        "आ रु॒क्मैरा यु॒धा नर॑ ऋ॒ष्वा ऋ॒ष्टीर॑सृक्षत ।",
        false,
        TextDirection::Auto,
    );
}

#[snapshot]
fn text_complex_4(page: &mut Page) {
    let mut surface = page.surface();
    surface.draw_text(
        Point::from_xy(0.0, 50.0),
        Font::new(NOTO_SANS_DEVANAGARI.clone(), 0).unwrap(),
        10.0,
        "अन्वे॑नाँ॒ अह॑ वि॒द्युतो॑ म॒रुतो॒ जज्झ॑तीरव भनर॑र्त॒ त्मना॑ दि॒वः ॥",
        false,
        TextDirection::Auto,
    );
}

#[snapshot]
// Tests https://github.com/typst/typst/issues/5654
fn text_small_caps(page: &mut Page) {
    let glyphs = vec![
        KrillaGlyph {
            glyph_id: GlyphId::new(2464),
            text_range: 0..1,
            x_advance: 0.529,
            x_offset: 0.0,
            y_offset: 0.0,
            y_advance: 0.0,
            location: None,
        },
        KrillaGlyph {
            glyph_id: GlyphId::new(2464),
            text_range: 1..2,
            x_advance: 0.529,
            x_offset: 0.0,
            y_offset: 0.0,
            y_advance: 0.0,
            location: None,
        },
    ];

    let mut surface = page.surface();
    surface.draw_glyphs(
        Point::from_xy(0.0, 50.0),
        &glyphs,
        Font::new(LIBERTINUS_SERIF.clone(), 0).unwrap(),
        "Tt",
        12.0,
        false,
    );
}

#[visreg(width = 98, height = 124)]
fn text_zalgo_outlined(surface: &mut Surface) {
    let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
    surface.draw_text(
        Point::from_xy(2.0, 85.0),
        font,
        32.0,
        "z͈̤̭͖̉͑́a̳ͫ́̇͑̽͒ͯlͨ͗̍̀̍̔̀ģ͔̫̫̄o̗̠͔̦͆̏̓͢",
        true,
        TextDirection::Auto,
    );
}

#[snapshot]
fn text_fill(page: &mut Page) {
    let mut surface = page.surface();
    surface.draw_text(
        Point::from_xy(0.0, 50.0),
        Font::new(NOTO_SANS.clone(), 0).unwrap(),
        16.0,
        "hi there",
        false,
        TextDirection::Auto,
    );
}

#[snapshot]
fn text_stroke(page: &mut Page) {
    let mut surface = page.surface();
    surface.set_stroke(Some(Stroke::default()));
    surface.draw_text(
        Point::from_xy(0.0, 50.0),
        Font::new(NOTO_SANS.clone(), 0).unwrap(),
        16.0,
        "hi there",
        false,
        TextDirection::Auto,
    );
}

// This would be nicer as a snapshot test, but since it's a system font
// we can't include it in the repository.
// The point of the test is to check that fonts that do have a bitmap table
// will still embed a CID font for glyphs that don't have an entry in the
// bitmap table instead of falling back to a Type3 font.
#[cfg(target_os = "macos")]
#[visreg(width = 43, height = 31)]
fn text_mixed_ttf_ebdt_font(surface: &mut Surface) {
    let data = std::fs::read("/System/Library/Fonts/Supplemental/PTSans.ttc").unwrap();
    let font = Font::new(data.into(), 0).unwrap();
    surface.draw_text(
        Point::from_xy(2.0, 26.0),
        font,
        32.0,
        "Hi!",
        false,
        TextDirection::Auto,
    );
}

fn text_notdef_impl(page: &mut Page, font_data: Data) {
    let mut surface = page.surface();
    surface.draw_text(
        Point::from_xy(0.0, 50.0),
        Font::new(font_data, 0).unwrap(),
        16.0,
        "a你好你",
        false,
        TextDirection::Auto,
    );
}

#[snapshot]
fn text_notdef_cff(page: &mut Page) {
    text_notdef_impl(page, LATIN_MODERN_ROMAN.clone());
}

#[snapshot]
fn text_notdef_ttf(page: &mut Page) {
    text_notdef_impl(page, NOTO_SANS.clone());
}

// See https://github.com/typst/typst/pull/5420#issuecomment-2768899483.
// Make sure snapshot is stable.
#[test]
fn text_two_fonts_reproducibility() {
    let render_single = || {
        let mut document = Document::new();
        let mut page = document.start_page();
        let mut surface = page.surface();

        surface.draw_text(
            Point::from_xy(0.0, 50.0),
            Font::new(NOTO_SANS.clone(), 0).unwrap(),
            16.0,
            "hi there",
            false,
            TextDirection::Auto,
        );
        surface.draw_text(
            Point::from_xy(0.0, 20.0),
            Font::new(NOTO_SANS_CJK.clone(), 0).unwrap(),
            16.0,
            "你好",
            false,
            TextDirection::Auto,
        );

        surface.finish();
        page.finish();
        document.finish().unwrap()
    };

    let expected = render_single();

    for _ in 0..10 {
        assert_eq!(expected, render_single());
    }
}

fn variable_impl(surface: &mut Surface, coords: Vec<Vec<(Tag, f32)>>, font: Data, text: &str) {
    let mut cur_y = 17.0;

    for coords in coords {
        let font = Font::new_variable(font.clone(), 0, &coords).unwrap();

        surface.draw_text(
            Point::from_xy(4.0, cur_y),
            font,
            16.0,
            text,
            false,
            TextDirection::Auto,
        );

        cur_y += 20.0;
    }
}

#[visreg(width = 178, height = 81)]
fn text_variable_font(surface: &mut Surface) {
    let coords = vec![
        vec![(Tag::new(b"wght"), 400.0)],
        vec![(Tag::new(b"wght"), 100.0)],
        vec![(Tag::new(b"wght"), 900.0)],
        vec![(Tag::new(b"wght"), 900.0), (Tag::new(b"wdth"), 62.5)],
    ];

    variable_impl(
        surface,
        coords,
        NOTO_SANS_VAR.clone(),
        "I love variable fonts!",
    );
}

#[snapshot]
fn text_variable_font_names(page: &mut Page) {
    // The subsets are named NotoSans-Regular, NotoSans-Thin and NotoSans_650wght_80wdth.
    let coords = vec![
        vec![],
        vec![(Tag::new(b"wght"), 100.0)],
        vec![(Tag::new(b"wght"), 650.0), (Tag::new(b"wdth"), 80.0)],
    ];

    let mut surface = page.surface();
    variable_impl(&mut surface, coords, NOTO_SANS_VAR.clone(), "Hi");
}

#[visreg(width = 161, height = 62)]
fn text_variable_font_cff2(surface: &mut Surface) {
    let coords = vec![
        vec![(Tag::new(b"wght"), 400.0)],
        vec![(Tag::new(b"wght"), 100.0)],
        vec![(Tag::new(b"wght"), 900.0)],
    ];

    variable_impl(
        surface,
        coords,
        CANTARELL_VAR.clone(),
        "I love variable fonts!",
    );
}

#[test]
fn text_font_with_zero_units_per_em() {
    let mut data = NOTO_SANS.as_ref().to_vec();
    let num_tables = u16::from_be_bytes([data[4], data[5]]) as usize;
    let head = (0..num_tables)
        .map(|i| 12 + i * 16)
        .find(|&record| &data[record..record + 4] == b"head")
        .map(|record| u32::from_be_bytes(data[record + 8..record + 12].try_into().unwrap()))
        .unwrap() as usize;
    data[head + 18..head + 20].copy_from_slice(&0u16.to_be_bytes());

    assert!(Font::new(data.into(), 0).is_none());
}

#[test]
fn text_non_finite_font_size() {
    let mut document = Document::new();
    let mut page = document.start_page();
    let mut surface = page.surface();

    for size in [f32::NAN, f32::INFINITY] {
        let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
        surface.push_opacity(NormalizedF32::new(0.5).unwrap());
        surface.draw_text(
            Point::from_xy(0.0, 50.0),
            font,
            size,
            "Text",
            false,
            TextDirection::Auto,
        );
        surface.pop();
    }

    surface.finish();
    page.finish();
    document.finish().unwrap();
}
