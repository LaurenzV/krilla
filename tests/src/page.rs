use std::num::NonZeroU32;

use krilla::geom::Rect;
use krilla::page::{NumberingStyle, PageLabel, PageSettings};
use krilla::Document;
use krilla_macros::{snapshot, visreg};
use tiny_skia_path::PathBuilder;

use crate::{blue_fill, green_fill, load_pdf, purple_fill, rect_to_path, red_fill};

fn media_box_impl(d: &mut Document, media_box: Rect) {
    let mut page = d.start_page_with(PageSettings::new(media_box));
    let mut surface = page.surface();
    surface.set_fill(Some(red_fill(0.5)));
    surface.draw_path(&rect_to_path(0.0, 0.0, 100.0, 100.0));
    surface.set_fill(Some(green_fill(0.5)));
    surface.draw_path(&rect_to_path(100.0, 0.0, 200.0, 100.0));
    surface.set_fill(Some(blue_fill(0.5)));
    surface.draw_path(&rect_to_path(0.0, 100.0, 100.0, 200.0));
    surface.set_fill(Some(purple_fill(0.5)));
    surface.draw_path(&rect_to_path(100.0, 100.0, 200.0, 200.0));
}

#[snapshot(document)]
fn page_label(d: &mut Document) {
    d.start_page_with(PageSettings::from_wh(200.0, 200.0).unwrap());
    d.start_page_with(PageSettings::from_wh(250.0, 200.0).unwrap());

    let settings = PageSettings::from_wh(250.0, 200.0)
        .unwrap()
        .with_page_label(PageLabel::new(
            Some(NumberingStyle::LowerRoman),
            None,
            NonZeroU32::new(2),
        ));

    d.start_page_with(settings);
}

#[snapshot(document)]
fn page_label_restarted_numbering(d: &mut Document) {
    // Two sections numbered "1, 2" and "1".
    for offset in [1, 2, 1] {
        let settings = PageSettings::from_wh(200.0, 200.0)
            .unwrap()
            .with_page_label(PageLabel::new(
                Some(NumberingStyle::Arabic),
                None,
                NonZeroU32::new(offset),
            ));

        d.start_page_with(settings);
    }
}

#[snapshot(document)]
fn page_label_without_offset(d: &mut Document) {
    for _ in 0..3 {
        let settings = PageSettings::from_wh(200.0, 200.0)
            .unwrap()
            .with_page_label(PageLabel::new(Some(NumberingStyle::Arabic), None, None));

        d.start_page_with(settings);
    }
}

#[snapshot(document)]
fn page_label_after_embedded_page(document: &mut Document) {
    let pdf = load_pdf("empty_pdf.pdf");
    document.embed_pdf_pages(&pdf, &[0]);

    let settings = PageSettings::from_wh(250.0, 200.0)
        .unwrap()
        .with_page_label(PageLabel::new(
            Some(NumberingStyle::LowerRoman),
            None,
            NonZeroU32::new(2),
        ));

    document.start_page_with(settings);
}

#[snapshot(document)]
fn page_with_crop_bleeding_trim_art_boxes(d: &mut Document) {
    // Create page settings with different boxes
    let page_settings = PageSettings::from_wh(200.0, 200.0)
        .unwrap()
        .with_crop_box(Some(Rect::from_xywh(10.0, 10.0, 180.0, 180.0).unwrap()))
        .with_bleed_box(Some(Rect::from_xywh(20.0, 20.0, 160.0, 160.0).unwrap()))
        .with_trim_box(Some(Rect::from_xywh(30.0, 30.0, 140.0, 140.0).unwrap()))
        .with_art_box(Some(Rect::from_xywh(40.0, 40.0, 120.0, 120.0).unwrap()));

    let _ = d.start_page_with(page_settings);
}

#[visreg(document)]
fn page_media_box_top_left(d: &mut Document) {
    media_box_impl(d, Rect::from_xywh(-100.0, -100.0, 200.0, 200.0).unwrap())
}

#[visreg(document)]
fn page_media_box_top_right(d: &mut Document) {
    media_box_impl(d, Rect::from_xywh(100.0, -100.0, 200.0, 200.0).unwrap())
}

#[visreg(document)]
fn page_media_box_bottom_left(d: &mut Document) {
    media_box_impl(d, Rect::from_xywh(-100.0, 100.0, 200.0, 200.0).unwrap())
}

#[visreg(document)]
fn page_media_box_bottom_right(d: &mut Document) {
    media_box_impl(d, Rect::from_xywh(100.0, 100.0, 200.0, 200.0).unwrap())
}

#[visreg(document)]
fn page_media_box_zoomed_out(d: &mut Document) {
    media_box_impl(d, Rect::from_xywh(-150.0, -200.0, 500.0, 500.0).unwrap())
}
