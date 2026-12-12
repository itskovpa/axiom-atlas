use super::*;

fn leg(side: usize, angle: f64, part: f64) -> Point {
    match side {
        0 => project(-angle / 2., 90. * (1. - part)),
        1 => project(angle * (part - 0.5), 0.),
        _ => project(angle / 2., 90. * part),
    }
}

impl Frame {
    fn sector(&mut self, center: Point, start: f64, end: f64, color: &str) {
        let edge = trace(
            |value| point(center, 58., start + (end - start) * value),
            1.,
        );
        let data = format!("M{} {}L{}Z", center.0, center.1, &edge[1..]);
        self.path(&data, INK, 2., color, false);
    }
    pub(super) fn flat(&mut self, beat: usize) {
        let (first, second, detail) = match beat {
            0 => (
                "A flat",
                "triangle",
                "Draw a line through the top,|parallel to the base.",
            ),
            1 => (
                "Matching",
                "angles",
                "The parallel lines give us|two equal pairs of angles.",
            ),
            2 => (
                "One straight",
                "angle",
                "The three corners fit|together exactly.",
            ),
            _ => (
                "What if",
                "we curve it?",
                "The proof relies on|flat geometry.",
            ),
        };
        self.heading(first, second, detail);
        let left = (700., 509.);
        let right = (1132., 509.);
        let top = (865., 220.);
        let alpha = 289_f64.atan2(165.);
        let beta = 289_f64.atan2(267.);
        self.line(left, right, WHITE, 4.);
        self.line(left, top, WHITE, 4.);
        self.line(right, top, WHITE, 4.);
        self.sector(left, -alpha, 0., MINT);
        self.sector(right, PI, PI + beta, CORAL);
        self.sector(top, beta, PI - alpha, GOLD);
        let length = ease((self.phase - 0.18) * 1.6);
        self.curve(
            |value| (612. + value * 580., top.1),
            length,
            WHITE,
            3.,
            true,
        );
        if self.phase > 1. {
            for (index, (start, angle, color)) in [(left, alpha, MINT), (right, beta, CORAL)]
                .into_iter()
                .enumerate()
            {
                let part = ease((self.phase - 1. - index as f64 * 0.32) * 1.75);
                let turn = if index == 0 {
                    PI * part - alpha
                } else {
                    PI * (1. - part)
                };
                self.group(part.min(0.9), 0., 0.);
                self.sector(lerp(start, top, part), turn, turn + angle, color);
                self.end();
            }
        }
        if beat >= 2 {
            self.reveal(2.);
            self.text((865., 174.), 69, "dc", WHITE, "180°");
            self.end();
        }
        for pos in [left, right, top] {
            self.circle(pos, 5., INK, 2., WHITE);
        }
    }
    pub(super) fn route(&mut self, angle: f64, distance: f64, labels: bool) {
        for side in 0..3 {
            let route = |amount| leg(side, angle, amount);
            let part = (distance - side as f64).clamp(0., 1.);
            if part > 0. {
                self.curve(route, part, INK, 9., false);
                self.curve(route, part, GOLD, 5., false);
            }
        }
        let pole = project(0., 90.);
        self.node(pole, WHITE);
        for side in 0..2 {
            if distance >= side as f64 + 1. {
                let corner = leg(side, angle, 1.);
                self.node(corner, WHITE);
                let direction = if side == 0 { -1. } else { 1. };
                let pos = (corner.0 + direction * 15., corner.1 + 40.);
                self.angle_label(pos, "90°");
            }
        }
        if labels {
            self.angle_label((pole.0 + 77., pole.1 + 3.), &format!("{angle:.0}°"));
        } else {
            self.text((916., 69.), 23, "bc", WHITE, "North Pole");
        }
        if distance > 0. && distance < 3. {
            let side = distance.floor() as usize;
            self.plane(
                |amount| leg(side, angle, amount),
                distance.fract(),
                0.74,
                WHITE,
            );
        }
    }
    fn angle_label(&mut self, pos: Point, text: &str) {
        write!(
            self.svg,
            "<rect x='{}' y='{}' width='85' height='42' rx='8' fill='{INK}'/>",
            pos.0 - 42.5,
            pos.1 - 29.
        )
        .unwrap();
        self.text(pos, 27, "bc", WHITE, text);
    }
    pub(super) fn sphere(&mut self, beat: usize, angle: Option<u32>) {
        if let Some(degrees) = angle {
            self.heading("Move the", "meridians.", &format!("90° + 90° + {degrees}°"));
            self.text((74., 566.), 97, "d", MINT, &format!("{}°", 180 + degrees));
            self.route(degrees as f64, 3., true);
            return;
        }
        let (first, second, detail) = match beat {
            4 => (
                "A curved",
                "world",
                "A great circle cuts the globe|into equal halves.",
            ),
            5 => ("Fly south.", "First leg", "North Pole to the equator."),
            6 => ("Turn east.", "Second leg", "One quarter of the equator."),
            7 => ("Turn north.", "Third leg", "Back to the North Pole."),
            8 => (
                "One more",
                "right angle",
                "The two meridians meet|at 90° at the pole.",
            ),
            9 => ("Three right", "angles!", "90° + 90° + 90°"),
            _ => (
                "The missing",
                "parallel",
                "Any two distinct great circles|meet at two opposite points.",
            ),
        };
        self.heading(first, second, detail);
        let equator = |amount: f64| project(180. * (amount - 0.5), 0.);
        self.curve(equator, ease((self.phase - 4.) * 1.6), WHITE, 2.4, true);
        if beat == 10 {
            let angle = ease((self.phase - 10.) * 1.6) * 0.92;
            self.curve(
                |amount| {
                    let param = (amount - 0.5) * PI;
                    (
                        CENTER.0 + RADIUS * param.sin(),
                        CENTER.1 + RADIUS * param.cos() * (TILT - angle).sin(),
                    )
                },
                1.,
                GOLD,
                5.,
                false,
            );
            for side in [-1., 1.] {
                self.node((CENTER.0 + side * RADIUS, CENTER.1), GOLD);
            }
        } else {
            let distance =
                (beat as f64 - 5. + ease((self.phase - beat as f64) * 1.22)).clamp(0., 3.);
            self.route(90., distance, beat >= 8);
            if beat == 9 {
                self.reveal(9.14);
                self.text((75., 567.), 105, "d", MINT, "270°");
                self.end();
            }
        }
    }
    pub(super) fn models(&mut self, beat: usize) {
        let (first, second, detail) = match beat {
            0 => (
                "Change one",
                "rule.",
                "Through this point, how many|lines miss the first line?",
            ),
            1 => ("Flat space", "Exactly one", "Euclidean geometry"),
            2 => (
                "Hyperbolic",
                "space",
                "Infinitely many lines miss|the first one. The rim is not|part of this world.",
            ),
            3 => (
                "Which world",
                "fits?",
                "A model describes something|about reality.",
            ),
            4 => (
                "How far",
                "are we going?",
                "A flat runway map works.|A globe fits longer trips.",
            ),
            5 => (
                "Check with",
                "evidence.",
                "We measure the universe.|We don’t choose its shape.",
            ),
            6 => (
                "Invented or",
                "discovered?",
                "Do mathematical truths exist|without us? People disagree.",
            ),
            _ => ("Choose the", "assumptions.", "Discover what follows."),
        };
        self.heading(first, second, detail);
        if beat <= 2 {
            let center = (910., 334.);
            let radius = 236.;
            let through = (910., 270.);
            let span = (radius * radius - 74_f64.powi(2)).sqrt();
            if beat == 2 {
                self.circle(center, radius, DIM, 2.5, "none");
            }
            self.line((910. - span, 408.), (910. + span, 408.), WHITE, 4.5);
            self.text((910., 464.), 27, "bc", WHITE, "First line");
            if beat > 0 {
                for step in -5_i32..=5 {
                    if step != 0 && beat < 2 {
                        continue;
                    }
                    let slope = step as f64 * 0.082 * ease((self.phase - 2.) * 1.8);
                    let offset = 64. * slope / (1. + slope * slope);
                    let half = (offset * offset
                        + (radius * radius - 64_f64.powi(2)) / (1. + slope * slope))
                        .sqrt();
                    let from = offset - half;
                    let to = offset + half;
                    self.line(
                        (910. + from, 270. + from * slope),
                        (910. + to, 270. + to * slope),
                        MINT,
                        if step == 0 { 4. } else { 2. },
                    );
                }
            }
            self.node(through, GOLD);
            self.text((910., 190.), 26, "bc", GOLD, "Point");
            if beat == 2 {
                self.text((910., 613.), 24, "c", DIM, "Klein disk model");
            }
        } else if beat < 6 {
            let route = |part: f64| project(-70. + part * 131., 18. + (PI * part).sin() * 29.);
            self.curve(route, 1., INK, 7., false);
            self.curve(route, 1., GOLD, 3.8, true);
            self.node(route(0.), GOLD);
            self.node(route(1.), GOLD);
            self.plane(route, 0.06 + (self.phase - 3.) * 0.29, 0.93, WHITE);
        } else {
            self.route(
                90.,
                if beat == 6 {
                    3.
                } else {
                    3. * ease(self.phase - 7.)
                },
                beat == 6 || self.phase > 7.93,
            );
        }
    }
}
