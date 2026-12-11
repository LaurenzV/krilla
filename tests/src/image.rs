use image::codecs::jpeg::JpegEncoder;
use image::ExtendedColorType;
use krilla::geom::{Size, Transform};
use krilla::image::Image;
use krilla::page::Page;
use krilla::surface::Surface;
use krilla::Document;
use krilla_macros::{snapshot, visreg};

use crate::{
    load_custom_image, load_gif_image, load_jpg_image, load_png_image, load_webp_image, ASSETS_PATH,
};

fn image_visreg_impl(surface: &mut Surface, name: &str, load_fn: fn(&str) -> Image) {
    let image = load_fn(name);
    let size = image.size();
    surface.draw_image(image, Size::from_wh(size.0 as f32, size.1 as f32).unwrap());
}

#[visreg(all)]
fn image_luma8_png(surface: &mut Surface) {
    image_visreg_impl(surface, "luma8.png", load_png_image);
}

#[visreg]
fn image_luma8_custom_png(surface: &mut Surface) {
    image_visreg_impl(surface, "luma8.png", load_custom_image);
}

#[visreg(all)]
fn image_luma16_png(surface: &mut Surface) {
    image_visreg_impl(surface, "luma16.png", load_png_image);
}

#[visreg(all)]
fn image_rgb8_png(surface: &mut Surface) {
    image_visreg_impl(surface, "rgb8.png", load_png_image);
}

#[visreg]
fn image_rgb8_custom_png(surface: &mut Surface) {
    image_visreg_impl(surface, "rgb8.png", load_custom_image);
}

#[visreg(all)]
fn image_rgb16_png(surface: &mut Surface) {
    image_visreg_impl(surface, "rgb16.png", load_png_image);
}

#[visreg(all)]
fn image_rgba8_png(surface: &mut Surface) {
    image_visreg_impl(surface, "rgba8.png", load_png_image);
}

#[snapshot]
fn image_rgba8_opaque(page: &mut Page) {
    image_visreg_impl(&mut page.surface(), "rgba8_opaque.png", load_png_image);
}

#[visreg]
fn image_rgba8_opaque(surface: &mut Surface) {
    image_visreg_impl(surface, "rgba8_opaque.png", load_png_image);
}

#[visreg(all)]
fn image_rgba16_png(surface: &mut Surface) {
    image_visreg_impl(surface, "rgba16.png", load_png_image);
}

#[snapshot]
fn image_rgba16_opaque(page: &mut Page) {
    image_visreg_impl(&mut page.surface(), "rgba16_opaque.png", load_png_image);
}

#[visreg]
fn image_rgba16_opaque(surface: &mut Surface) {
    image_visreg_impl(surface, "rgba16_opaque.png", load_png_image);
}

#[visreg]
fn image_rgba16_custom_png(surface: &mut Surface) {
    image_visreg_impl(surface, "rgba16.png", load_custom_image);
}

#[visreg(pdfium, mupdf, pdfbox, poppler, quartz)]
fn image_luma8_jpg(surface: &mut Surface) {
    image_visreg_impl(surface, "luma8.jpg", load_jpg_image);
}

fn striped_jpeg(width: u32, height: u32) -> Image {
    const COLORS: [[u8; 3]; 8] = [
        [230, 40, 40],
        [240, 140, 30],
        [240, 220, 40],
        [60, 180, 60],
        [40, 190, 200],
        [40, 90, 220],
        [130, 60, 200],
        [220, 50, 160],
    ];

    let length = u64::from(width.max(height));
    let mut pixels = Vec::with_capacity((width * height * 3) as usize);
    for y in 0..height {
        for x in 0..width {
            let position = u64::from(if width >= height { x } else { y });
            pixels.extend_from_slice(&COLORS[(position * 8 / length) as usize]);
        }
    }

    let mut data = Vec::new();
    JpegEncoder::new_with_quality(&mut data, 90)
        .encode(&pixels, width, height, ExtendedColorType::Rgb8)
        .unwrap();
    Image::from_jpeg(data.into(), false).unwrap()
}

#[visreg(all)]
fn image_jpeg_max_dimensions(surface: &mut Surface) {
    let max = u32::from(u16::MAX / 2);

    surface.draw_image(striped_jpeg(max, 16), Size::from_wh(200.0, 100.0).unwrap());

    surface.push_transform(&Transform::from_translate(0.0, 100.0));
    surface.draw_image(striped_jpeg(16, max), Size::from_wh(200.0, 100.0).unwrap());
    surface.pop();
}

#[visreg(pdfium, mupdf, pdfbox, poppler, quartz)]
fn image_rgb8_jpg(surface: &mut Surface) {
    image_visreg_impl(surface, "rgb8.jpg", load_jpg_image);
}

#[visreg(pdfium, mupdf, pdfbox, poppler, quartz)]
fn image_cmyk_jpg(surface: &mut Surface) {
    image_visreg_impl(surface, "cmyk.jpg", load_jpg_image);
}

#[visreg(all)]
fn image_rgb8_gif(surface: &mut Surface) {
    image_visreg_impl(surface, "rgb8.gif", load_gif_image);
}

#[visreg(all)]
fn image_rgba8_gif(surface: &mut Surface) {
    image_visreg_impl(surface, "rgba8.gif", load_gif_image);
}

#[visreg(all)]
fn image_rgba8_webp(surface: &mut Surface) {
    image_visreg_impl(surface, "rgba8.webp", load_webp_image);
}

#[visreg]
fn image_cmyk_icc_jpg(surface: &mut Surface) {
    image_visreg_impl(surface, "ccyk_icc.jpg", load_jpg_image);
}

#[visreg]
fn image_rgb8_icc_jpg(surface: &mut Surface) {
    image_visreg_impl(surface, "rgb8_icc.jpg", load_jpg_image);
}

#[visreg]
fn image_luma8_icc_png(surface: &mut Surface) {
    image_visreg_impl(surface, "luma8_icc.png", load_png_image);
}

#[visreg]
fn image_rgba8_icc_png(surface: &mut Surface) {
    image_visreg_impl(surface, "rgba8_icc.png", load_png_image);
}

#[visreg]
fn image_rgb8_icc_png(surface: &mut Surface) {
    image_visreg_impl(surface, "rgb8_icc.png", load_png_image);
}

#[visreg(width = 100, height = 80)]
fn image_resized(surface: &mut Surface) {
    let image = load_png_image("rgba8.png");
    surface.draw_image(image, Size::from_wh(100.0, 80.0).unwrap());
}

#[snapshot]
fn image_rgb8(page: &mut Page) {
    let mut surface = page.surface();
    let image = load_png_image("rgb8.png");
    let size = Size::from_wh(image.size().0 as f32, image.size().1 as f32).unwrap();
    surface.draw_image(image, size);
}

// See https://github.com/typst/typst/issues/7268#issuecomment-3497148544.
// The image has a APP14 marker with CMYK but it actually is RGB. This was
// fixed in zune_jpeg 0.5.
#[snapshot]
fn image_rgb8_app14_cmyk(page: &mut Page) {
    let mut surface = page.surface();
    let image = load_jpg_image("rgb8_app14_cmyk.jpg");
    let size = Size::from_wh(image.size().0 as f32, image.size().1 as f32).unwrap();
    surface.draw_image(image, size);
}

#[snapshot]
fn image_luma8(page: &mut Page) {
    let mut surface = page.surface();
    let image = load_png_image("luma8.png");
    let size = Size::from_wh(image.size().0 as f32, image.size().1 as f32).unwrap();
    surface.draw_image(image, size);
}

#[snapshot]
fn image_rgba16(page: &mut Page) {
    let mut surface = page.surface();
    let image = load_png_image("rgba16.png");
    let size = Size::from_wh(image.size().0 as f32, image.size().1 as f32).unwrap();
    surface.draw_image(image, size);
}

#[snapshot]
fn image_luma16(page: &mut Page) {
    let mut surface = page.surface();
    let image = load_png_image("luma16.png");
    let size = Size::from_wh(image.size().0 as f32, image.size().1 as f32).unwrap();
    surface.draw_image(image, size);
}

#[snapshot(document)]
fn image_deduplicate(document: &mut Document) {
    let size = load_png_image("luma8.png").size();
    let size = Size::from_wh(size.0 as f32, size.1 as f32).unwrap();
    let mut page = document.start_page();
    let mut surface = page.surface();
    surface.draw_image(load_png_image("luma8.png"), size);
    surface.draw_image(load_png_image("luma8.png"), size);
    surface.finish();

    page.finish();

    let mut page = document.start_page();
    let mut surface = page.surface();
    surface.draw_image(load_png_image("luma8.png"), size);
}

#[snapshot]
fn image_interpolate(page: &mut Page) {
    let image = Image::from_png(
        std::fs::read(ASSETS_PATH.join("images").join("rgba8.png"))
            .unwrap()
            .into(),
        true,
    )
    .unwrap();
    let size = image.size();
    let size = Size::from_wh(size.0 as f32, size.1 as f32).unwrap();
    let mut surface = page.surface();
    surface.draw_image(image, size);
}

#[snapshot(settings_2)]
// See https://github.com/LaurenzV/krilla/issues/152
fn image_no_device_cs(page: &mut Page) {
    let mut surface = page.surface();
    let image = load_png_image("rgb8.png");
    let size = Size::from_wh(image.size().0 as f32, image.size().1 as f32).unwrap();
    surface.draw_image(image, size);
}
