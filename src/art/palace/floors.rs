use super::*;
use std::collections::{HashSet, VecDeque};

const ORIGIN: Point = (0., 0.);
const WINDOW: Point = (860., 337.);
const RADIUS: f64 = 278.;

fn norm(pos: Point) -> f64 {
    pos.0 * pos.0 + pos.1 * pos.1
}
fn difference(first: Point, second: Point) -> Point {
    (first.0 - second.0, first.1 - second.1)
}
fn cross(first: Point, second: Point) -> f64 {
    first.0 * second.1 - first.1 * second.0
}

fn arc(first: Point, second: Point) -> Option<Point> {
    let det = 2. * cross(first, second);
    if det.abs() < 1e-10 {
        return None;
    }
    let left = 1. + norm(first);
    let right = 1. + norm(second);
    Some((
        (left * second.1 - right * first.1) / det,
        (right * first.0 - left * second.0) / det,
    ))
}
fn translate(pos: Point, shift: f64) -> Point {
    let denom = 1. - 2. * shift * pos.0 + shift * shift * norm(pos);
    (
        ((1. + shift * shift) * pos.0 - shift * (1. + norm(pos))) / denom,
        (1. - shift * shift) * pos.1 / denom,
    )
}

struct Tile {
    corners: [Point; 4],
    center: Point,
    ring: usize,
}
fn tile_radius(count: usize) -> f64 {
    let half = PI / count as f64;
    ((PI / 4. + half).cos() / (PI / 4. - half).cos()).sqrt()
}
fn tiles(count: usize) -> Vec<Tile> {
    let radius = tile_radius(count);
    let corners = std::array::from_fn(|index| point(ORIGIN, radius, index as f64 * PI / 2.));
    let mut queue = VecDeque::from([Tile {
        corners,
        center: ORIGIN,
        ring: 0,
    }]);
    let mut visited = HashSet::new();
    let mut result = Vec::new();
    while let Some(tile) = queue.pop_front() {
        let center = tile.center;
        let key = (
            (center.0 * 100000.).round() as i32,
            (center.1 * 100000.).round() as i32,
        );
        if !visited.insert(key) || norm(center) > 0.994f64.powi(2) {
            continue;
        }
        for side in 0..4 {
            let first = tile.corners[side];
            let second = tile.corners[(side + 1) % 4];
            let pivot = arc(first, second);
            let reflect = |pos: Point| match pivot {
                Some(center) => lerp(
                    center,
                    pos,
                    (norm(center) - 1.) / norm(difference(pos, center)),
                ),
                None => {
                    let direction = difference(first, second);
                    let projection = (pos.0 * direction.0 + pos.1 * direction.1) / norm(direction);
                    lerp(pos, lerp(ORIGIN, direction, projection), 2.)
                }
            };
            queue.push_back(Tile {
                corners: tile.corners.map(reflect),
                center: reflect(center),
                ring: tile.ring + 1,
            });
        }
        result.push(Tile {
            corners: tile.corners.map(|pos| translate(pos, radius)),
            center: translate(center, radius),
            ring: tile.ring,
        });
    }
    result
}
thread_local! {
    static FIVE:Vec<Tile>=tiles(5);
    static SIX:Vec<Tile>=tiles(6);
}

fn curved(path: &mut String, first: Point, second: Point) {
    if let Some(pivot) = arc(first, second) {
        let radius = (norm(pivot) - 1.).max(0.).sqrt();
        let clockwise =
            usize::from(cross(difference(first, pivot), difference(second, pivot)) > 0.);
        write!(
            path,
            "A{radius:.5} {radius:.5} 0 0 {clockwise} {:.5} {:.5}",
            second.0, second.1
        )
        .unwrap();
    } else {
        write!(path, "L{:.5} {:.5}", second.0, second.1).unwrap();
    }
}

impl Frame {
    fn caption_left(&mut self, top: &str, bottom: &str, line: &str, detail: &str) {
        self.text((75., 235.), 61, "d", IVORY, top);
        self.text((75., 308.), 65, "di", SUN, bottom);
        self.text((78., 397.), 33, "b", ICE, line);
        self.text((78., 444.), 28, "", IVORY, detail);
    }
    fn mosaic(&mut self, count: usize, growth: f64, shift: f64) {
        self.place(WINDOW, RADIUS, 0.);
        self.circle(ORIGIN, 1., SUN, 0.009, "#12162e");
        let mut data: [String; 6] = Default::default();
        let mut fine = String::new();
        let mut studs = Vec::new();
        let field = if count == 5 { &FIVE } else { &SIX };
        field.with(|cells| {
            for tile in cells {
                let center = translate(tile.center, shift);
                if norm(center) > 0.992f64.powi(2) || tile.ring > 2 + (growth * 12.) as usize {
                    continue;
                }
                let corners = tile.corners.map(|pos| translate(pos, shift));
                let path = &mut data[tile.ring % 6];
                write!(path, "M{:.5} {:.5}", corners[0].0, corners[0].1).unwrap();
                for side in 0..4 {
                    curved(path, corners[side], corners[(side + 1) % 4]);
                }
                path.push('Z');
                let span = (1. - norm(center)) * 0.31;
                if span > 0.026 {
                    studs.push((center, span));
                    for corner in corners {
                        let near = lerp(center, corner, 0.14);
                        let far = lerp(center, corner, 0.83);
                        write!(
                            fine,
                            "M{:.4} {:.4}L{:.4} {:.4}",
                            near.0, near.1, far.0, far.1
                        )
                        .unwrap();
                    }
                }
            }
        });
        for (shade, path) in data.iter().enumerate() {
            if !path.is_empty() {
                self.path(
                    path,
                    "#ffd986",
                    0.006,
                    [
                        "#158c96", "#372657", "#b94951", "#155d84", "#302755", "#0b8d87",
                    ][shade],
                    false,
                );
            }
        }
        self.path(&fine, "#ffe2a8", 0.0028, "none", false);
        for (pos, span) in studs {
            self.circle(
                pos,
                span * 0.16,
                SUN,
                0.004,
                if span > 0.11 { PEARL } else { NIGHT },
            );
        }
        self.circle(ORIGIN, 1.028, BRASS, 0.004, "none");
        self.end();
    }
    pub(super) fn tiling(&mut self, count: usize, growth: f64, shift: f64) {
        self.caption_left(
            if count == 4 {
                "Euclidean"
            } else {
                "Hyperbolic"
            },
            "floor",
            &format!("{count} × {}° = 360°", 360 / count),
            if count == 4 {
                "Flat surface"
            } else {
                "A map of curved space"
            },
        );
        if count == 4 {
            for col in 0..6 {
                for row in 0..6 {
                    self.square(
                        (
                            WINDOW.0 + (col as f64 - 2.5) * 86.,
                            WINDOW.1 + (row as f64 - 2.5) * 86.,
                        ),
                        86.,
                        0.,
                        if (row + col) % 2 == 0 {
                            TILE
                        } else {
                            "#64365d"
                        },
                    );
                }
            }
        } else {
            self.mosaic(count, growth, shift);
        }
        let corner = (WINDOW.0 - RADIUS * shift, WINDOW.1);
        let size = 1. - shift * shift;
        self.circle(corner, 26. * size, NIGHT, 6. * size, "none");
        self.circle(corner, 26. * size, IVORY, 3. * size, "none");
        self.jewel(corner, 12. * size, true);
    }
    pub(super) fn floor_lab(&mut self, count: usize, shift: f64) {
        self.tiling(count, 1., shift);
        if shift == 0. {
            let distance = if count == 4 {
                43. * 2f64.sqrt()
            } else {
                RADIUS * tile_radius(count)
            };
            for index in 0..count {
                let angle =
                    if count == 4 { PI / 4. } else { PI } + TAU * index as f64 / count as f64;
                let pos = point(WINDOW, distance, angle);
                self.circle(pos, 21., SUN, 2., NIGHT);
                self.label((pos.0, pos.1 + 9.), 26, IVORY, &(index + 1).to_string());
            }
        }
    }
    pub(super) fn floor(&mut self, beat: usize) {
        let progress = self.motion();
        match beat {
            0 => self.tiling(4, 1., 0.),
            1..=4 => {
                let flat = beat == 1;
                self.caption_left(
                    if flat { "Flat surface" } else { "Hyperbolic" },
                    if flat { "One line" } else { "surface" },
                    [
                        "One line misses the red line.",
                        "Infinitely many miss.",
                        "Curves meet the rim at 90°.",
                        "The rim is out of reach.",
                    ][beat - 1],
                    "Through the golden point",
                );
                self.place(WINDOW, RADIUS, 0.);
                if flat {
                    self.path("M-1 0H1", ICE, 0.014, "none", false);
                    self.path("M-1 .5H1", ROSE, 0.018, "none", false);
                } else {
                    self.circle(ORIGIN, 1., SUN, 0.009, "url(#pool)");
                    let mut path = String::new();
                    let height = 1. / 1.52;
                    let extent = (1f64 - height * height).sqrt();
                    write!(path, "M{} {height}", -extent).unwrap();
                    curved(&mut path, (-extent, height), (extent, height));
                    self.path(&path, ROSE, 0.018, "none", false);
                    for index in -5..=5 {
                        let angle = index as f64 * 0.142 * if beat == 2 { progress } else { 1. };
                        self.line(
                            point(ORIGIN, 1., angle),
                            point(ORIGIN, 1., angle + PI),
                            ICE,
                            0.006,
                        );
                    }
                    if beat == 4 {
                        self.circle((0., -(progress * 2.7).tanh()), 0.024, IVORY, 0.004, PEARL);
                    }
                }
                self.circle(ORIGIN, 0.034, IVORY, 0.005, PEARL);
                self.end();
            }
            5 | 6 => {
                self.caption_left(
                    "A different",
                    "square",
                    if beat == 5 {
                        "Four 72° angles"
                    } else {
                        "5 × 72° = 360°"
                    },
                    "Equal sides, equal angles",
                );
                self.place(WINDOW, RADIUS, 0.);
                self.circle(ORIGIN, 1., BRASS, 0.008, "url(#pool)");
                FIVE.with(|cells| {
                    let mut path = String::new();
                    let corners = cells[0].corners;
                    write!(path, "M{} {}", corners[0].0, corners[0].1).unwrap();
                    for side in 0..4 {
                        curved(&mut path, corners[side], corners[(side + 1) % 4]);
                    }
                    for index in 0..5 {
                        if beat == 5 && index != 0 {
                            break;
                        }
                        self.place(
                            ORIGIN,
                            if index == 0 {
                                1.
                            } else {
                                ease(5. * progress - index as f64 + 0.38)
                            },
                            72. * index as f64,
                        );
                        self.path(
                            &path,
                            SUN,
                            0.009,
                            [TILE, "#833364", TILE, "#834052", "#493473"][index],
                            false,
                        );
                        self.circle(cells[0].center, 0.035, IVORY, 0.005, PEARL);
                        self.end();
                    }
                });
                self.end();
                self.jewel(WINDOW, 10., true);
            }
            7 => self.tiling(5, progress, 0.),
            _ => self.tiling(5, 1., 0.73 * (self.phase * PI).sin().powi(2)),
        }
    }
    pub(super) fn finale(&mut self, beat: usize) {
        if beat == 0 {
            self.headline(
                "One foundation, two floors",
                "The same set rules describe both kinds of floor.",
            );
            for row in 0..6 {
                for col in 0..6 {
                    self.square(
                        (204. + col as f64 * 62., 184. + row as f64 * 62.),
                        62.,
                        0.,
                        if (row + col) % 2 == 0 {
                            TILE
                        } else {
                            "#6c4365"
                        },
                    );
                }
            }
            self.place((284., 95.), 0.72, 0.);
            self.mosaic(5, 1., 0.);
            self.end();
        } else {
            self.rosette((915., 344.), 250. + 21. * self.motion(), self.time * 2.2);
            if beat == 1 {
                self.caption_left(
                    "Invented",
                    "or discovered?",
                    "We choose the rules.",
                    "We discover what follows.",
                );
            } else {
                self.caption_left("The Infinite", "Palace", "Axioms II", "End of the film");
            }
        }
    }
}
