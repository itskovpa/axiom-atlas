use axiom_atlas::art::{CENTER, RADIUS, TILT};
use image::{Rgb, RgbImage, codecs::jpeg::JpegEncoder};
use resvg::tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};
use serde_json::Value;
use std::fs::File;

fn continents() -> Pixmap {
    let data: Value =
        serde_json::from_slice(&std::fs::read("assets/land.geojson").unwrap()).unwrap();
    let mut mask = Pixmap::new(4320, 2160).unwrap();
    for item in data["features"].as_array().unwrap() {
        let geometry = &item["geometry"];
        assert_eq!(geometry["type"], "Polygon");
        let mut path = PathBuilder::new();
        for ring in geometry["coordinates"].as_array().unwrap() {
            for (index, point) in ring.as_array().unwrap().iter().enumerate() {
                let east = (point[0].as_f64().unwrap() as f32 + 180.) * 12.;
                let south = (90. - point[1].as_f64().unwrap() as f32) * 12.;
                if index == 0 {
                    path.move_to(east, south)
                } else {
                    path.line_to(east, south)
                }
            }
            path.close();
        }
        mask.fill_path(
            &path.finish().unwrap(),
            &Paint::default(),
            FillRule::EvenOdd,
            Transform::identity(),
            None,
        );
    }
    mask
}

fn land(mask: &Pixmap, lon: f64, lat: f64) -> f64 {
    let col = ((lon + 180.).rem_euclid(360.) * 12.) as u32;
    let row = ((90. - lat) * 12.) as u32;
    mask.pixel(col, row)
        .map_or(0., |pixel| pixel.alpha() as f64 / 255.)
}

fn hash(col: i32, row: i32) -> f64 {
    let mut seed = (col as u32).wrapping_mul(3134768179) ^ (row as u32).wrapping_mul(1705730633);
    seed = (seed ^ seed >> 16).wrapping_mul(0x7feb352d);
    seed = (seed ^ seed >> 15).wrapping_mul(0x846ca68b);
    (seed ^ seed >> 16) as f64 / u32::MAX as f64
}

fn noise(east: f64, south: f64, step: f64) -> f64 {
    let col = (east / step).floor() as i32;
    let row = (south / step).floor() as i32;
    let blend = |offset: f64| offset * offset * (3. - 2. * offset);
    let dx = blend(east / step - col as f64);
    let dy = blend(south / step - row as f64);
    let along = |line| hash(col, line) * (1. - dx) + hash(col + 1, line) * dx;
    along(row) * (1. - dy) + along(row + 1) * dy
}

fn mix(from: [f64; 3], to: [f64; 3], factor: f64) -> [f64; 3] {
    std::array::from_fn(|index| from[index] + (to[index] - from[index]) * factor.clamp(0., 1.))
}

fn world(mask: &Pixmap, east: f64, south: f64, grain: f64) -> [f64; 3] {
    let depth = (1. - east * east - south * south).max(0.).sqrt();
    let lat = (-south * TILT.cos() + depth * TILT.sin())
        .clamp(-1., 1.)
        .asin()
        .to_degrees();
    let lon = east
        .atan2(depth * TILT.cos() + south * TILT.sin())
        .to_degrees()
        + 15.;
    let coast = land(mask, lon, lat);
    let rough = noise(east, south, 0.065) * 0.45
        + noise(east, south, 0.016) * 0.32
        + noise(east, south, 0.006) * 0.23;
    let sun = (-0.56 * east - 0.64 * south + depth * 0.52 + 0.12).clamp(0., 1.);
    let ocean = mix([8., 24., 56.], [22., 118., 160.], sun * 0.88 + rough * 0.16);
    let ground = mix(
        [22., 75., 101.],
        [114., 227., 198.],
        sun * 0.85 + rough * 0.30 - 0.07,
    );
    let mut color = mix(ocean, ground, coast);
    let line = |angle: f64| ((angle + 7.5).rem_euclid(15.) - 7.5).abs();
    let grid = (line(lat) * 4.).min(line(lon) * 4. * lat.to_radians().cos());
    color = mix(color, [169., 240., 235.], (1. - grid).max(0.) * 0.42);
    color = mix(color, [112., 211., 250.], (1. - depth).powi(5) * 0.95);
    color.map(|channel| channel + grain * (9. + rough * 17.))
}

fn canvas(mask: &Pixmap, name: &str) -> RgbImage {
    let mut image = RgbImage::new(1920, 1080);
    image.enumerate_pixels_mut().for_each(|(col, row, pixel)| {
        let east = col as f64 / 1.5;
        let south = row as f64 / 1.5;
        let grain = hash(col as i32, row as i32) - 0.5;
        let dx = (east - CENTER.0) / RADIUS;
        let dy = (south - CENTER.1) / RADIUS;
        let radius = dx.hypot(dy);
        let color = if name == "paper" {
            let lon = (east - 646.) * 0.07576 - 106.82;
            let lat = 39.19 + (east - 646.) * 0.00672 - (south - 345.) * 0.056;
            let coast = land(mask, lon, lat);
            let grid = if (lon + 1.).rem_euclid(5.) < 0.064 || lat.rem_euclid(5.) < 0.048 {
                0.11
            } else {
                0.
            };
            let stripe = if (east + south).rem_euclid(4.) < 1. {
                0.09
            } else {
                0.
            };
            let fade = ((east - 250.) / 800.).clamp(0.06, 1.);
            let ink = (grid + (1. - coast) * (0.32 + stripe)) * fade;
            mix([251., 241., 214.], [128., 177., 177.], ink).map(|channel| channel + grain * 13.)
        } else if name == "earth" && radius <= 1. {
            world(mask, dx, dy, grain)
        } else {
            let cloud = noise(east, south, 165.) * 0.45
                + noise(east, south, 79.) * 0.32
                + noise(east, south, 28.) * 0.16
                + noise(east, south, 8.) * 0.07;
            let nebula = (-(south - 585. + east * 0.36).powi(2) / 56000.).exp() * cloud * 0.35;
            let light = (-(radius * 0.85).powi(2)).exp();
            let mut color = mix([6., 14., 33.], [19., 81., 125.], light * 0.72 + nebula);
            if name == "earth" {
                color = mix(color, [72., 180., 204.], 0.42 * (-(radius - 1.) * 9.).exp())
            }
            let speck = if grain > 0.49935 {
                (grain - 0.49935) * 165000.
            } else {
                0.
            };
            color.map(|channel| channel + grain * 6. + speck)
        };
        *pixel = Rgb(color.map(|channel| channel.clamp(0., 255.) as u8));
    });
    image
}

pub fn make() {
    let mask = continents();
    for name in ["sky", "earth", "paper"] {
        let image = canvas(&mask, name);
        let file = File::create(format!("out/{name}.jpg")).unwrap();
        JpegEncoder::new_with_quality(file, 94)
            .encode_image(&image)
            .unwrap();
    }
}
