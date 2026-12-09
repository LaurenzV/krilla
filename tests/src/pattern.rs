mod shading {
    use krilla::color::rgb;
    use krilla::geom::Transform;
    use krilla::num::NormalizedF32;
    use krilla::page::Page;
    use krilla::paint::{
        Fill, LinearGradient, RadialGradient, SpreadMethod, Stop, Stroke, SweepGradient,
    };
    use krilla::surface::Surface;
    use krilla_macros::{snapshot, visreg};

    use crate::{
        rect_to_path, stops_with_1_solid, stops_with_2_solid_1, stops_with_3_luma,
        stops_with_3_solid_1,
    };

    #[visreg(all, width = 160, height = 160)]
    fn pattern_linear_gradient_pad(surface: &mut Surface) {
        surface.push_transform(&Transform::from_translate(-20.0, -20.0));

        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = LinearGradient {
            x1: 50.0,
            y1: 0.0,
            x2: 150.0,
            y2: 0.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Pad,
            stops: stops_with_2_solid_1(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);

        surface.pop();
    }

    #[visreg(all, width = 160, height = 160)]
    fn pattern_linear_gradient_repeat(surface: &mut Surface) {
        surface.push_transform(&Transform::from_translate(-20.0, -20.0));

        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = LinearGradient {
            x1: 50.0,
            y1: 0.0,
            x2: 150.0,
            y2: 0.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Repeat,
            stops: stops_with_2_solid_1(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);

        surface.pop();
    }

    fn linear_gradient_with_opacity() -> LinearGradient {
        LinearGradient {
            x1: 20.0,
            y1: 0.0,
            x2: 180.0,
            y2: 0.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Pad,
            stops: vec![
                Stop {
                    offset: NormalizedF32::ZERO,
                    color: rgb::Color::new(255, 0, 0).into(),
                    opacity: NormalizedF32::new(0.5).unwrap(),
                },
                Stop {
                    offset: NormalizedF32::ONE,
                    color: rgb::Color::new(255, 0, 0).into(),
                    opacity: NormalizedF32::new(0.2).unwrap(),
                },
            ],
            anti_alias: false,
        }
    }

    #[visreg(all, settings_2, width = 160, height = 160)]
    fn pattern_linear_gradient_with_opacity_icc(surface: &mut Surface) {
        surface.push_transform(&Transform::from_translate(-20.0, -20.0));

        surface.set_fill(Some(Fill {
            paint: linear_gradient_with_opacity().into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&rect_to_path(20.0, 20.0, 180.0, 180.0));

        surface.pop();
    }

    #[snapshot(settings_2)]
    fn pattern_linear_gradient_with_opacity_icc(page: &mut Page) {
        let mut surface = page.surface();
        surface.set_fill(Some(Fill {
            paint: linear_gradient_with_opacity().into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&rect_to_path(20.0, 20.0, 180.0, 180.0));
    }

    #[visreg(all, width = 160, height = 160)]
    fn pattern_sweep_gradient_pad(surface: &mut Surface) {
        surface.push_transform(&Transform::from_translate(-20.0, -20.0));

        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = SweepGradient {
            cx: 100.0,
            cy: 100.0,
            start_angle: 0.0,
            end_angle: 90.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Pad,
            stops: stops_with_2_solid_1(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);

        surface.pop();
    }

    #[visreg(all, width = 160, height = 160)]
    fn pattern_sweep_gradient_repeat(surface: &mut Surface) {
        surface.push_transform(&Transform::from_translate(-20.0, -20.0));

        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = SweepGradient {
            cx: 100.0,
            cy: 100.0,
            start_angle: 0.0,
            end_angle: 90.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Repeat,
            stops: stops_with_2_solid_1(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);

        surface.pop();
    }

    #[visreg(width = 200, height = 100)]
    fn pattern_single_stop_gradient_with_opacity(surface: &mut Surface) {
        let paint = || {
            LinearGradient {
                x1: 0.0,
                y1: 0.0,
                x2: 200.0,
                y2: 0.0,
                transform: Default::default(),
                spread_method: SpreadMethod::Pad,
                stops: vec![Stop {
                    offset: NormalizedF32::ZERO,
                    color: rgb::Color::new(255, 0, 0).into(),
                    opacity: NormalizedF32::new(0.5).unwrap(),
                }],
                anti_alias: false,
            }
            .into()
        };

        surface.set_fill(Some(Fill {
            paint: paint(),
            ..Default::default()
        }));
        surface.draw_path(&rect_to_path(10.0, 10.0, 90.0, 90.0));

        surface.set_fill(None);
        surface.set_stroke(Some(Stroke {
            paint: paint(),
            width: 10.0,
            ..Default::default()
        }));
        surface.draw_path(&rect_to_path(115.0, 15.0, 185.0, 85.0));
    }

    #[visreg(all, width = 160, height = 160)]
    fn pattern_radial_gradient_pad(surface: &mut Surface) {
        surface.push_transform(&Transform::from_translate(-20.0, -20.0));

        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = RadialGradient {
            cx: 100.0,
            cy: 100.0,
            cr: 30.0,
            fx: 120.0,
            fy: 120.0,
            fr: 60.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Pad,
            stops: stops_with_3_solid_1(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);

        surface.pop();
    }

    // Should be turned into a solid color.
    #[snapshot]
    fn pattern_gradient_single_stop(page: &mut Page) {
        let mut surface = page.surface();

        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = RadialGradient {
            cx: 100.0,
            cy: 100.0,
            cr: 30.0,
            fx: 120.0,
            fy: 120.0,
            fr: 60.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Pad,
            stops: stops_with_1_solid(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);
    }

    #[snapshot]
    fn pattern_luma_stops(page: &mut Page) {
        let mut surface = page.surface();

        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = RadialGradient {
            cx: 100.0,
            cy: 100.0,
            cr: 30.0,
            fx: 120.0,
            fy: 120.0,
            fr: 60.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Pad,
            stops: stops_with_3_luma(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);
    }
}

mod tiling {
    use krilla::geom::Transform;
    use krilla::num::NormalizedF32;
    use krilla::paint::{Fill, Pattern};
    use krilla::surface::Surface;
    use krilla_macros::visreg;

    use crate::{basic_pattern_stream, rect_to_path};

    #[visreg(all, width = 160, height = 160)]
    fn pattern_tiling_basic(surface: &mut Surface) {
        surface.push_transform(&Transform::from_translate(-20.0, -20.0));

        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let stream_builder = surface.stream_builder();
        let pattern_stream = basic_pattern_stream(stream_builder);

        let pattern = Pattern {
            stream: pattern_stream,
            transform: Default::default(),
            width: 20.0,
            height: 20.0,
        };

        surface.set_fill(Some(Fill {
            paint: pattern.into(),
            opacity: NormalizedF32::new(0.5).unwrap(),
            rule: Default::default(),
        }));
        surface.draw_path(&path);

        surface.pop();
    }
}
