use krilla::color::rgb;
use krilla::geom::{PathBuilder, Transform};
use krilla::page::Page;
use krilla::paint::{LineCap, Paint, Stroke};
use krilla::surface::Surface;
use krilla_macros::{snapshot, visreg};

use crate::{cmyk_fill, gray_fill, rect_to_path, red_fill, red_stroke};

#[snapshot]
fn path_with_rgb(page: &mut Page) {
    let mut surface = page.surface();
    let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
    let fill = red_fill(1.0);
    surface.set_fill(Some(fill));
    surface.draw_path(&path);
}

#[snapshot]
fn path_with_luma(page: &mut Page) {
    let mut surface = page.surface();
    let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
    let fill = gray_fill(1.0);
    surface.set_fill(Some(fill));
    surface.draw_path(&path);
}

#[snapshot]
fn path_with_rgb_and_opacity(page: &mut Page) {
    let mut surface = page.surface();
    let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
    let fill = red_fill(0.5);
    surface.set_fill(Some(fill));
    surface.draw_path(&path);
}

#[snapshot]
fn path_with_cmyk(page: &mut Page) {
    let mut surface = page.surface();
    let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
    let fill = cmyk_fill(1.0);
    surface.set_fill(Some(fill));
    surface.draw_path(&path);
}

// The width and height should not have more decimals than the coordinates.
#[snapshot]
fn path_rect_with_decimals(page: &mut Page) {
    let mut surface = page.surface();
    surface.set_fill(Some(red_fill(1.0)));
    surface.draw_path(&rect_to_path(20.228, 26.406, 20.459, 122.417));
    surface.draw_path(&rect_to_path(151.748, 22.41, 151.516, 26.4));
    // A width of 80 would be shorter, but move the right edge to 140.
    surface.draw_path(&rect_to_path(60.000004, 40.0, 140.00002, 60.0));
}

// None of these are equivalent to the `re` operator.
#[snapshot]
fn path_not_quite_rect(page: &mut Page) {
    let mut surface = page.surface();
    surface.set_stroke(Some(red_stroke(1.0, 2.0)));

    // Not closed.
    let mut builder = PathBuilder::new();
    builder.move_to(20.0, 20.0);
    builder.line_to(80.0, 20.0);
    builder.line_to(80.0, 80.0);
    builder.line_to(20.0, 80.0);
    surface.draw_path(&builder.finish().unwrap());

    // Starts with a vertical line, so dashes would start elsewhere.
    let mut builder = PathBuilder::new();
    builder.move_to(120.0, 20.0);
    builder.line_to(120.0, 80.0);
    builder.line_to(180.0, 80.0);
    builder.line_to(180.0, 20.0);
    builder.close();
    surface.draw_path(&builder.finish().unwrap());

    // Not axis-aligned.
    let mut builder = PathBuilder::new();
    builder.move_to(20.0, 120.0);
    builder.line_to(80.0, 120.0);
    builder.line_to(90.0, 180.0);
    builder.line_to(30.0, 180.0);
    builder.close();
    surface.draw_path(&builder.finish().unwrap());
}

#[visreg(all, width = 160, height = 160)]
fn path_with_cmyk(surface: &mut Surface) {
    surface.push_transform(&Transform::from_translate(-20.0, -20.0));

    let path = rect_to_path(20.0, 20.0, 180.0, 180.0);

    surface.set_fill(Some(cmyk_fill(1.0)));
    surface.draw_path(&path);

    surface.pop();
}

#[visreg(all, settings_6, width = 160, height = 160)]
fn path_with_cmyk_icc(surface: &mut Surface) {
    surface.push_transform(&Transform::from_translate(-20.0, -20.0));

    let path = rect_to_path(20.0, 20.0, 180.0, 180.0);

    surface.set_fill(Some(cmyk_fill(1.0)));
    surface.draw_path(&path);

    surface.pop();
}

#[visreg(all, settings_6, width = 90, height = 70)]
fn path_line_zero_length_with_stroke(surface: &mut Surface) {
    surface.push_transform(&Transform::from_translate(-35.0, -35.0));

    for (i, line_cap) in [LineCap::Butt, LineCap::Round, LineCap::Square]
        .into_iter()
        .enumerate()
    {
        for j in 0..2 {
            let mut path = PathBuilder::new();
            let x = (i + 1) as f32 * 40.0;
            let y = (j + 1) as f32 * 40.0;
            path.move_to(x, y);
            path.line_to(x, y + j as f32 * 20.0);
            let path = path.finish().unwrap();

            let mut stroke = red_stroke(1.0, 10.0);
            stroke.line_cap = line_cap;
            surface.set_stroke(Some(stroke));

            surface.draw_path(&path);
        }
    }

    surface.pop();
}
