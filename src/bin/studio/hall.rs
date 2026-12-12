use super::{HEIGHT, Options, Pixmap, Transform, Tree, WIDTH, media};
use image::{Rgb, RgbImage, codecs::jpeg::JpegEncoder, imageops};
use std::{f64::consts::TAU, fmt::Write, fs::File};

fn arches() -> Pixmap {
    let mut scene = String::from(
        r#"<svg xmlns='http://www.w3.org/2000/svg' width='1280' height='720'>
    <defs><linearGradient id='pillar'><stop stop-color='#070d20'/><stop offset='.38' stop-color='#211a39'/><stop offset='.87' stop-color='#454464'/><stop offset='1' stop-color='#d49559'/></linearGradient>
    <linearGradient id='door' x2='0' y2='1'><stop stop-color='#091330'/><stop offset='.6' stop-color='#11668b'/><stop offset='1' stop-color='#f59954'/></linearGradient>
    <g id='wall' stroke='#bf814d' stroke-width='1'>
    <path d='M-163 0V-312 Q-163 -420 0 -520 Q163 -420 163 -312V0' fill='url(#door)'/>
    <path d='M-156 0V-312 Q-156 -420 0 -510 Q156 -420 156 -312V0 M-140 0V-312 Q-140 -420 0 -490 Q140 -420 140 -312V0' fill='none' stroke='#ffe39c' stroke-width='2'/>
    <path d='M-130 -9V-315 Q-130 -418 0 -480 Q130 -418 130 -315V-9L105 -9V-315 Q105 -403 0 -454 Q-105 -403 -105 -315V-9Z' fill='#122139'/>
    <path d='M-177 0V-312H-141V0 M141 0V-312H177V0' fill='url(#pillar)'/>
    <path d='M-182 0V-20H-135V0 M135 0V-20H182V0 M-182 -334H-135V-324L-144 -304H-175L-182 -324Z M182 -334H135V-324L144 -304H175L182 -324Z' fill='url(#pillar)' stroke-width='3'/>
    <path d='M0 -450V-290M-18 -266L0 -288L18 -266V-215L0 -192L-18 -215Z' fill='#ffc169' stroke='#ffeabd' stroke-width='2'/>
    <path d='M0 -279L10 -258V-226L0 -208L-10 -226V-258Z' fill='#fffad4'/>
    <circle cy='-385' r='46' stroke='#ffa154' fill='#181739'/>"#,
    );
    for angle in (0..360).step_by(30) {
        write!(scene,"<path transform='translate(0 -385) rotate({angle})' d='M0 0L-8 -22L0 -42L8 -22Z' fill='#1da6ae' stroke='#fee698'/>").unwrap();
    }
    for index in 0..15 {
        let height = index * 18 + 30;
        write!(scene,"<path d='M-158 -{height}l8 -9 -8 -9 -8 9Z M158 -{height}l8 -9 -8 -9 -8 9Z' fill='#06304e'/>").unwrap();
    }
    scene.push_str("</g></defs><rect width='1280' height='720' fill='#08132a'/>");
    for floor in (0..12).rev() {
        let size = 1.64 * 0.79f64.powi(floor);
        write!(
            scene,
            "<g transform='translate(640 456) scale({size})' opacity='{:.3}'>",
            0.94 - 0.045 * floor as f64
        )
        .unwrap();
        for side in [1, -1] {
            write!(
                scene,
                "<use href='#wall' transform='translate({} 120)'/>",
                side * 462
            )
            .unwrap();
        }
        scene.push_str("<path d='M-300 120V-108Q-300 -310 0 -408Q300 -310 300 -108V120' fill='#07142b' stroke='#825838' stroke-width='5'/><path d='M-294 120V-108Q-294 -310 0 -400Q294 -310 294 -108V120' fill='none' stroke='#d2975b' stroke-width='1'/></g>");
    }
    scene.push_str("<use href='#wall' transform='translate(640 467) scale(.16)'/></svg>");
    let mut image = Pixmap::new(WIDTH, HEIGHT).unwrap();
    let tree = Tree::from_str(&scene, &Options::default()).unwrap();
    resvg::render(&tree, Transform::from_scale(1.5, 1.5), &mut image.as_mut());
    image
}

fn noise(seed: u32) -> f64 {
    let mut bits = seed.wrapping_mul(0x9e3779b9);
    bits = (bits ^ (bits >> 16)).wrapping_mul(0x21f0aaad);
    (bits ^ (bits >> 15)) as f64 / u32::MAX as f64
}

pub fn make() {
    let walls = arches();
    for (name, tint, exposure) in [
        ("sky", [28., 73., 102.], 0.30),
        ("paper", [91., 33., 72.], 0.22),
        ("earth", [13., 51., 72.], 1.0),
    ] {
        let mut image = RgbImage::from_fn(WIDTH, HEIGHT, |col, row| {
            let grain = noise(col + WIDTH * row) - 0.5;
            let east = col as f64 / 960. - 1.;
            let down = row as f64 / 540. - 1.;
            let depth = (down - 0.30).max(0.);
            let ripple = (down * 213. + (down * 90.).sin() * 4.).sin() + grain;
            let mirror = (col as f64 + depth * ripple * 12.).clamp(0., 1919.) as u32;
            let level = (row as f64 - depth * (905. + ripple * 61.)).clamp(0., 1079.) as u32;
            let offset = ((level * WIDTH + mirror) * 4) as usize;
            let glow = (-2.8 * east * east - 1.6 * down * down).exp();
            let azimuth = east.atan2(down - 0.42);
            let ray = (azimuth * 85. + (azimuth * 124.).cos() * 2.).sin() * 0.06
                + (azimuth * 25.).cos() * 0.1;
            let visibility = if depth > 0. { 0.52 - depth * 0.55 } else { 1. };
            let distance = (east * east + 0.32 * down * down).sqrt();
            let stone = (distance * 55. + (azimuth * 18.).sin() * 2.).sin();
            let light = glow * (0.62 + ray + stone * 0.018);
            Rgb(std::array::from_fn(|channel| {
                let building = f64::from(walls.data()[offset + channel]);
                let shade = if name == "earth" {
                    0.19 + 0.81 * ((east + 0.89) / 0.42).clamp(0., 1.)
                } else {
                    1.
                };
                let color = [5., 7., 22.][channel]
                    + light * tint[channel]
                    + shade * exposure * visibility * building * (1. - 0.58 * glow);
                (color + grain * 6.).clamp(0., 255.) as u8
            }))
        });
        for index in 1..2200 {
            let angle = noise(index) * TAU;
            let radius = noise(index + 5500).sqrt();
            let col = (960. + angle.cos() * radius * 1300.) as u32;
            let row = (540. + angle.sin() * radius * 720.) as u32;
            if col < WIDTH && row < HEIGHT && col > 0 && row > 0 {
                let value = (noise(index + 8000) * 125. + 60.) as u8;
                image.put_pixel(col, row, Rgb([value, value, value]));
            }
        }
        let bloom = imageops::blur(
            &imageops::resize(&image, 480, 270, imageops::FilterType::Triangle),
            6.,
        );
        for (col, row, pixel) in image.enumerate_pixels_mut() {
            let light = bloom.get_pixel(col / 4, row / 4);
            for channel in 0..3 {
                pixel[channel] =
                    pixel[channel].saturating_add(light[channel].saturating_sub(52) / 2);
            }
        }
        let file = File::create(media(&format!("{name}.jpg"))).unwrap();
        JpegEncoder::new_with_quality(file, 94)
            .encode_image(&image)
            .unwrap();
    }
}
