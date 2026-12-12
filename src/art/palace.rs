use super::{Film, Frame, PI, Point, TAU, Write, ease, lerp, point};
mod floors;
mod infinity;
pub use infinity::light;
mod numbers;

const IVORY: &str = "#fff6df";
const SUN: &str = "#ffcb70";
const ICE: &str = "#76ffed";
const LILAC: &str = "#deb7ff";
const ROSE: &str = "#ff8e88";
const NIGHT: &str = "#0a112b";
const AQUA: &str = "#167889";
const PEARL: &str = "url(#pearl)";
const BRASS: &str = "url(#brass)";
const TILE: &str = "url(#tile)";
const MID: Point = (640., 339.);
const OPEN: &str = r#"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1280 720' width='1280' height='720' stroke-linejoin='round' stroke-linecap='round'>
<defs>
<radialGradient id='pearl' cx='.36' cy='.26' r='.8'><stop stop-color='#fffce7'/><stop offset='.38' stop-color='#ffdf86'/><stop offset='.79' stop-color='#ff9939'/><stop offset='1' stop-color='#ae3f21'/></radialGradient>
<linearGradient id='brass' x1='0' x2='1' y1='0' y2='1'><stop stop-color='#d5792a'/><stop offset='.33' stop-color='#ffeba5'/><stop offset='.68' stop-color='#ffd574'/><stop offset='1' stop-color='#b25026'/></linearGradient>
<linearGradient id='tile' x1='0' x2='1' y1='0' y2='1'><stop stop-color='#58f5d6'/><stop offset='.52' stop-color='#1291ab'/><stop offset='1' stop-color='#0a345e'/></linearGradient>
<radialGradient id='pool' cx='.4' cy='.3' r='.73'><stop stop-color='#20385b'/><stop offset='.78' stop-color='#0a1435'/><stop offset='1' stop-color='#286985'/></radialGradient>
<radialGradient id='light'><stop stop-color='#fffbe3'/><stop offset='.21' stop-color='#ffb438' stop-opacity='.64'/><stop offset='.55' stop-color='#fc753d' stop-opacity='.16'/><stop offset='1' stop-color='#fc7738' stop-opacity='0'/></radialGradient>
</defs>"#;

pub fn draw(film: &Film, time: f64, lab: Option<Lab>) -> Frame {
    let cue = &film.cues[film.index(time)];
    let beat = cue.beat;
    let chapter = cue.chapter;
    let phase = if lab.is_some() {
        1.
    } else {
        ((time - cue.start) / (cue.end - cue.start)).clamp(0., 1.)
    };
    let background = match (chapter, beat) {
        (0, 0..=1) | (12, _) => "earth",
        (1 | 4 | 8 | 10, _) => "paper",
        _ => "sky",
    };
    let mut frame = Frame {
        background,
        phase,
        time,
        svg: String::with_capacity(24576),
    };
    frame.svg.push_str(OPEN);
    frame.dust();
    match (chapter, lab) {
        (_, Some(Lab::Lamps(count))) => frame.switches(4, Some(count)),
        (_, Some(Lab::List(seed))) => frame.diagonal(5, seed),
        (_, Some(Lab::Graph(which))) => frame.loops(9, Some(which)),
        (_, Some(Lab::Floor(count, travel))) => frame.floor_lab(count, travel),
        (0, _) => frame.opening(beat, time - cue.start),
        (1, _) => frame.empty(beat),
        (2, _) => frame.steps(beat),
        (3, _) => frame.ledger(beat),
        (4, _) => frame.cut(beat),
        (5, _) => frame.switches(beat, None),
        (6, _) => frame.diagonal(beat, 3),
        (7, _) => frame.tower(beat),
        (8, _) => frame.loops(beat, None),
        (9, _) => frame.keys(beat),
        (10, _) => frame.continuum(beat),
        (11, _) => frame.floor(beat),
        _ => frame.finale(beat),
    }
    if lab.is_none() {
        let edge = (time - film.start(chapter)).min(film.start(chapter + 1) - time);
        if edge < 0.86 && time > 1. && time < film.duration - 4. {
            let amount = 1. - ease(edge / 0.86);
            frame.group(amount, 0., 0.);
            frame.path("M0 0H1280V720H0Z", "none", 0., NIGHT, false);
            frame.rosette((640., 360.), 140. + 680. * (1. - amount), time * 22.);
            frame.end();
        }
    }
    frame.svg.push_str("</svg>");
    frame
}

impl Frame {
    fn motion(&self) -> f64 {
        ease((self.phase - 0.09) * 1.48)
    }
    fn place(&mut self, pos: Point, scale: f64, angle: f64) {
        write!(
            self.svg,
            "<g transform='translate({:.2} {:.2}) scale({:.4}) rotate({:.3})'>",
            pos.0,
            pos.1,
            scale.max(0.0001),
            angle
        )
        .unwrap();
    }
    fn label(&mut self, pos: Point, size: u32, color: &str, title: &str) {
        self.text(pos, size, "cb", color, title);
    }
    fn headline(&mut self, title: &str, detail: &str) {
        self.text(
            (640., 92.),
            if title.chars().count() > 31 { 49 } else { 59 },
            "dc",
            IVORY,
            title,
        );
        self.group(
            0.32 + 0.68 * ease(self.phase * 4.),
            0.,
            9. * (1. - ease(self.phase * 4.)),
        );
        self.label(
            (640., 594.),
            if detail.chars().count() > 49 { 30 } else { 36 },
            SUN,
            detail,
        );
        self.end();
    }
    fn glow(&mut self, pos: Point, radius: f64) {
        self.circle(pos, radius, "none", 0., "url(#light)");
    }
    fn jewel(&mut self, pos: Point, radius: f64, lit: bool) {
        if lit {
            self.glow(pos, radius * 2.7);
        }
        self.circle(
            pos,
            radius,
            if lit { IVORY } else { "#78acbf" },
            1.7,
            if lit { PEARL } else { NIGHT },
        );
        if lit && radius > 10. {
            self.circle(
                (pos.0 - radius * 0.26, pos.1 - radius * 0.33),
                radius * 0.23,
                "none",
                0.,
                IVORY,
            );
        }
    }
    fn dust(&mut self) {
        for index in 0..45 {
            let seed = index as f64;
            let depth = 0.5 + 0.5 * (seed * 11.37).sin();
            let pos = (
                640. + (seed * 88.9 + self.time * 0.005).sin() * 628.,
                (seed * 41.54 - self.time * (3. + depth * 6.)).rem_euclid(730.),
            );
            let radius = (0.45 + depth) * (1.2 + 0.68 * (self.time * 1.3 + seed).sin());
            if index % 6 == 0 {
                self.glow(pos, radius * 6.);
            }
            self.circle(
                pos,
                radius,
                "none",
                0.,
                if index % 2 == 0 { SUN } else { ICE },
            );
        }
    }
    fn rosette(&mut self, center: Point, radius: f64, spin: f64) {
        self.place(center, radius / 250., spin);
        let origin = (0., 0.);
        for (size, weight) in [
            (255., 1.),
            (247., 4.),
            (232., 2.),
            (199., 2.),
            (189., 1.),
            (120., 3.),
        ] {
            self.circle(origin, size, BRASS, weight, "none");
        }
        for index in 0..24 {
            self.place(origin, 1., 15. * index as f64);
            self.path(
                "M0 -244 L-12 -225L0 -211L12 -225Z",
                SUN,
                1.,
                if index % 2 == 0 { TILE } else { "#763b64" },
                false,
            );
            self.path(
                "M0 -37 Q-8 -123 -56 -153 Q-11 -180 0 -217 Q11 -180 56 -153 Q8 -123 0 -37Z",
                BRASS,
                2.,
                "none",
                false,
            );
            self.path(
                "M0 -46 Q-6 -136 -20 -166 L0 -198 L20 -166 Q6 -136 0 -46Z",
                SUN,
                1.9,
                if index % 3 == 0 { "#8f395d" } else { TILE },
                false,
            );
            self.path("M0 -182L-9 -159L0 -134L9 -159Z", SUN, 1.2, NIGHT, false);
            self.end();
        }
        self.circle(origin, 119., BRASS, 4., "url(#pool)");
        for index in 0..12 {
            self.place(origin, 1., 30. * index as f64 - spin * 2.);
            self.path("M0 -110L-46 -34L0 15L46 -34Z", SUN, 2., "none", false);
            self.path("M0 -100L-12 -66L0 -24L12 -66Z", SUN, 1., BRASS, false);
            self.end();
        }
        self.glow(origin, 85.);
        self.jewel(origin, 21., true);
        self.end();
    }
    fn square(&mut self, pos: Point, side: f64, rotation: f64, fill: &str) {
        self.place(pos, side / 160., rotation);
        self.path("M-80 -80H80V80H-80Z", SUN, 3., fill, false);
        self.path(
            "M-73 -73H73V73H-73Z M0 -70L70 0L0 70L-70 0Z M-43 -43H43V43H-43Z",
            IVORY,
            1.8,
            "none",
            false,
        );
        self.path(
            "M0 -55L15 -15L55 0L15 15L0 55L-15 15L-55 0L-15 -15Z",
            SUN,
            2.,
            NIGHT,
            false,
        );
        self.jewel((0., 0.), 9., true);
        self.end();
    }
    fn opening(&mut self, beat: usize, elapsed: f64) {
        let motion = self.motion();
        match beat {
            0 => {
                self.rosette((912., 348.), 278. + 9. * motion, self.time * 2.5);
                self.text((85., 242.), 85, "d", IVORY, "The Infinite");
                self.text((81., 362.), 139, "di", SUN, "Palace");
                self.text((90., 415.), 29, "b", IVORY, "Axioms II");
            }
            1 => {
                self.rosette((640., 305.), 132. + 57. * motion, -self.time * 3.);
                for (index, title) in ["Numbers", "Lengths", "Patterns"].iter().enumerate() {
                    let east = 270. + index as f64 * 370.;
                    self.group(ease(self.phase * 5. - index as f64 * 1.35), 0., 0.);
                    self.text((east, 546.), 48, "dc", IVORY, title);
                    self.end();
                }
            }
            2..=4 => {
                self.headline(
                    ["The entrance", "No room left", "Save this tile"][beat - 2],
                    [
                        "Five equal squares. One corner.",
                        "4 × 90° = 360°",
                        "We’ll come back for it.",
                    ][beat - 2],
                );
                for index in 0..4 {
                    let angle = PI / 4. + index as f64 * PI / 2.;
                    let push = match beat {
                        2 => 1. - ease(self.phase * 3. - index as f64 * 0.52),
                        4 => motion,
                        _ => 0.,
                    };
                    self.square(
                        point((520., 332.), 128.7 + push * 790., angle),
                        182.,
                        push * 45.,
                        if index % 2 == 0 { TILE } else { "#632d63" },
                    );
                }
                self.square(
                    (
                        if beat == 4 {
                            946. - motion * 306.
                        } else {
                            946.
                        },
                        333.,
                    ),
                    182. + if beat == 4 { motion * 89. } else { 0. },
                    if beat == 4 { 45. * motion } else { 0. },
                    BRASS,
                );
                if beat == 3 {
                    self.glow((520., 332.), 54.);
                    self.label((805., 349.), 63, IVORY, "?");
                }
            }
            5..=7 => {
                self.headline(
                    [
                        "Nothing to build with?",
                        "A set holds sets",
                        "Axiom and proof",
                    ][beat - 5],
                    [
                        "No numbers. No lengths. No bricks.",
                        "A set is a collection. Its contents are its members.",
                        "Choose a rule. Follow its consequences.",
                    ][beat - 5],
                );
                if beat <= 6 {
                    self.circle(MID, 164., BRASS, 4., "url(#pool)");
                    if beat == 6 {
                        for index in 0..3 {
                            let center =
                                point(MID, 87., self.time * 0.24 + index as f64 * TAU / 3.);
                            self.circle(center, 59. * motion, ICE, 2., NIGHT);
                            if index > 0 {
                                self.circle(center, 24. * motion, SUN, 3., "none");
                            }
                        }
                    } else {
                        self.glow(MID, 125. * (1. - motion));
                    }
                } else {
                    for index in 0..3 {
                        let center = (260. + 380. * index as f64, 334.);
                        if index > 0 {
                            self.line((center.0 - 258., 334.), (center.0 - 122., 334.), ICE, 3.);
                        }
                        self.circle(center, 116., BRASS, 3., "url(#pool)");
                        self.label(
                            (center.0, 347.),
                            36,
                            IVORY,
                            ["Rule", "Proof", "Result"][index],
                        );
                    }
                    self.glow((380. + 520. * motion, 334.), 46.);
                }
            }
            8 | 9 => {
                self.headline(
                    "One rule book for sets",
                    if beat == 8 {
                        "Zermelo–Fraenkel set theory with the axiom of choice"
                    } else {
                        "Two names and one rule, shortened to ZFC."
                    },
                );
                for (index, (letter, name, detail)) in [
                    ("Z", "Zermelo", "Mathematician"),
                    ("F", "Fraenkel", "Mathematician"),
                    ("C", "Choice", "A rule about picking"),
                ]
                .into_iter()
                .enumerate()
                {
                    let east = 273. + index as f64 * 367.;
                    let start = if beat == 8 {
                        [5.46, 6.27, 7.04][index]
                    } else {
                        [0.11, 1.82, 4.92][index]
                    };
                    let pulse = ease((elapsed - start) * 5.5);
                    let accent = if index == 2 { ICE } else { SUN };
                    self.group(0.35 + 0.65 * pulse, 0., 0.);
                    self.circle((east, 275.), 111. + pulse * 6., accent, 3., "url(#pool)");
                    self.glow(
                        point(
                            (east, 275.),
                            111. + pulse * 6.,
                            self.time * 0.43 + index as f64 * 1.52,
                        ),
                        37.,
                    );
                    self.text((east, 320.), 130, "dc", accent, letter);
                    self.label((east, 463.), 43, IVORY, name);
                    self.label((east, 513.), 26, accent, detail);
                    self.end();
                }
            }
            _ => {
                self.headline(
                    "Ten starting points in our version",
                    "Two recipes make infinitely many rules. Other lists differ.",
                );
                for (index, name) in [
                    "Start with nothing",
                    "Compare sets",
                    "Pair two things",
                    "Pool the contents",
                    "Count without end",
                    "Filter a set",
                    "Gather all selections",
                    "Collect the results",
                    "Rule out loops",
                    "Pick one from each",
                ]
                .iter()
                .enumerate()
                {
                    let center = (
                        365. + (index / 5) as f64 * 536.,
                        177. + (index % 5) as f64 * 79.,
                    );
                    let schema = matches!(index, 5 | 7);
                    self.group(ease(5. * self.phase + 0.56 - index as f64 * 0.31), 0., 0.);
                    self.jewel((center.0 - 208., center.1), 11., true);
                    self.label(
                        (center.0, center.1 + 12.),
                        33,
                        if schema { ICE } else { IVORY },
                        name,
                    );
                    self.end();
                }
            }
        }
    }
}
pub const STOPS: [usize; 4] = [5, 6, 8, 11];

#[derive(Clone, Copy)]
pub enum Lab {
    Lamps(usize),
    List(usize),
    Graph(usize),
    Floor(usize, f64),
}
impl Lab {
    pub fn for_chapter(chapter: usize) -> Option<Self> {
        match chapter {
            5 => Some(Self::Lamps(3)),
            6 => Some(Self::List(3)),
            8 => Some(Self::Graph(0)),
            11 => Some(Self::Floor(5, 0.)),
            _ => None,
        }
    }
}
