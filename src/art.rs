use crate::story::Film;
use std::f64::consts::{PI, TAU};
use std::fmt::Write;
mod lessons;
pub use lessons::timetable;
#[cfg(feature = "palace")]
pub mod palace;
mod triangles;
pub const STOPS: [usize; 3] = [1, 4, 6];

pub type Point = (f64, f64);
pub const CENTER: Point = (916., 346.);
pub const RADIUS: f64 = 248.;
pub const TILT: f64 = 0.47;
const WHITE: &str = "#fff3d8";
const GOLD: &str = "#ffbf58";
const MINT: &str = "#83ebd4";
const DIM: &str = "#b6cddd";
const INK: &str = "#102841";
const RED: &str = "#bc3b21";
const TEAL: &str = "#00675f";
const CORAL: &str = "#ff9078";

#[derive(Clone, Copy, PartialEq)]
pub enum Lab {
    Flights(bool),
    Angle(u32),
    Clash(u8),
}

impl Lab {
    pub fn for_chapter(chapter: usize) -> Option<Self> {
        match chapter {
            1 => Some(Self::Flights(false)),
            4 => Some(Self::Angle(90)),
            6 => Some(Self::Clash(7)),
            _ => None,
        }
    }
}

pub struct Frame {
    pub background: &'static str,
    pub svg: String,
    phase: f64,
    time: f64,
}

fn ease(value: f64) -> f64 {
    let part = value.clamp(0., 1.);
    part * part * (3. - 2. * part)
}
fn point(center: Point, radius: f64, angle: f64) -> Point {
    (
        center.0 + radius * angle.cos(),
        center.1 + radius * angle.sin(),
    )
}
fn lerp(from: Point, to: Point, amount: f64) -> Point {
    (
        from.0 + (to.0 - from.0) * amount,
        from.1 + (to.1 - from.1) * amount,
    )
}
fn project(lon: f64, lat: f64) -> Point {
    let (east, depth) = lon.to_radians().sin_cos();
    let (north, level) = lat.to_radians().sin_cos();
    (
        CENTER.0 + RADIUS * level * east,
        CENTER.1 + RADIUS * (level * depth * TILT.sin() - north * TILT.cos()),
    )
}

impl Frame {
    fn text(&mut self, pos: Point, size: u32, style: &str, color: &str, content: &str) {
        let face = if style.contains('d') {
            "DM Serif Display"
        } else {
            "Lato"
        };
        let weight = if style.contains('b') {
            "bold"
        } else {
            "normal"
        };
        let slant = if style.contains('i') {
            "italic"
        } else {
            "normal"
        };
        let anchor = if style.contains('c') {
            "middle"
        } else {
            "start"
        };
        let text = content.replace('&', "&amp;").replace('<', "&lt;");
        write!(self.svg,"<text x='{}' y='{}' font-family='{face}' font-size='{size}' font-weight='{weight}' font-style='{slant}' text-anchor='{anchor}' fill='{color}'>{text}</text>",pos.0,pos.1).unwrap();
    }
    fn path(&mut self, data: &str, color: &str, width: f64, fill: &str, dash: bool) {
        let pattern = if dash { "stroke-dasharray='7 11'" } else { "" };
        write!(
            self.svg,
            "<path d='{data}' fill='{fill}' stroke='{color}' stroke-width='{width}' {pattern}/>"
        )
        .unwrap();
    }
    fn line(&mut self, from: Point, to: Point, color: &str, width: f64) {
        self.path(
            &format!("M{} {}L{} {}", from.0, from.1, to.0, to.1),
            color,
            width,
            "none",
            false,
        );
    }
    fn circle(&mut self, center: Point, radius: f64, color: &str, width: f64, fill: &str) {
        write!(self.svg,"<circle cx='{}' cy='{}' r='{radius}' fill='{fill}' stroke='{color}' stroke-width='{width}'/>",center.0,center.1).unwrap();
    }
    fn group(&mut self, alpha: f64, dx: f64, dy: f64) {
        write!(
            self.svg,
            "<g opacity='{:.3}' transform='translate({dx:.2} {dy:.2})'>",
            alpha.clamp(0., 1.)
        )
        .unwrap();
    }
    fn end(&mut self) {
        self.svg.push_str("</g>");
    }
    fn reveal(&mut self, start: f64) {
        let amount = ease((self.phase - start) * 4.);
        self.group(amount, 0., 18. * (1. - amount));
    }
    fn curve(
        &mut self,
        route: impl Fn(f64) -> Point,
        progress: f64,
        color: &str,
        width: f64,
        dashed: bool,
    ) {
        let data = trace(route, progress);
        self.path(&data, color, width, "none", dashed);
    }
    fn plane(&mut self, route: impl Fn(f64) -> Point, progress: f64, scale: f64, fill: &str) {
        let (east, south) = route(progress);
        let before = route(progress - 0.001);
        let angle = (south - before.1).atan2(east - before.0).to_degrees();
        write!(
            self.svg,
            "<g transform='translate({east} {south}) rotate({angle}) scale({scale})'>"
        )
        .unwrap();
        self.path("M32 0 Q30 -4 21 -4 L9 -4 L-6 -30 L-11 -30 L-5 -4 L-21 -3 L-27 -12 L-30 -12 L-28 0 L-30 12 L-27 12 L-21 3 L-5 4 L-11 30 L-6 30 L9 4 L21 4 Q30 4 32 0Z",INK,1.8,fill,false);
        self.end();
    }
    fn star(&mut self, center: Point, radius: f64, color: &str) {
        let (east, south) = center;
        write!(
            self.svg,
            "<g transform='translate({east} {south}) scale({radius})'>"
        )
        .unwrap();
        self.path(
            "M0 -1Q.06 -.06 .78 0Q.06 .06 0 1Q-.06 .06 -.78 0Q-.06 -.06 0 -1Z",
            "none",
            0.,
            color,
            false,
        );
        self.end();
    }
    fn node(&mut self, center: Point, color: &str) {
        let pulse = (self.time * 0.58).fract();
        self.group(0.65 * (1. - pulse), 0., 0.);
        self.circle(center, 10. + pulse * 17., color, 1.8, "none");
        self.end();
        self.circle(center, 7., INK, 2.4, color);
    }
    fn heading(&mut self, first: &str, second: &str, detail: &str) {
        let light = self.background == "paper";
        let (main, accent, body) = if light {
            (INK, RED, INK)
        } else {
            (WHITE, GOLD, DIM)
        };
        self.text((77., 262.), 78, "d", main, first);
        self.text((77., 350.), 78, "di", accent, second);
        self.line(
            (81., 396.),
            (152. + 25. * ease(self.phase * 2.), 396.),
            accent,
            3.,
        );
        for (index, line) in detail.split('|').enumerate() {
            self.text((80., 454. + index as f64 * 42.), 31, "", body, line)
        }
    }
    fn stars(&mut self) {
        for (index, (east, south, size)) in [
            (83., 85., 9.),
            (534., 142., 15.),
            (423., 588., 8.),
            (1136., 95., 10.),
            (1200., 517., 13.),
            (625., 557., 7.),
            (730., 92., 5.),
            (1024., 624., 7.),
        ]
        .into_iter()
        .enumerate()
        {
            self.star(
                (east, south),
                size * (1. + 0.26 * (self.time * 1.6 + index as f64).sin()),
                if index % 2 == 0 { GOLD } else { WHITE },
            );
        }
    }
    fn rings(&mut self, center: Point, radius: f64) {
        self.group(0.48, 0., 0.);
        self.circle(center, radius, MINT, 1., "none");
        let mut ticks = String::new();
        for step in 0..120 {
            let angle = TAU * step as f64 / 120. + self.time * 0.009;
            let start = point(center, radius + 6., angle);
            let end = point(
                center,
                radius
                    + if step % 10 == 0 {
                        21.
                    } else if step % 5 == 0 {
                        14.
                    } else {
                        9.
                    },
                angle,
            );
            write!(
                ticks,
                "M{:.1} {:.1}L{:.1} {:.1}",
                start.0, start.1, end.0, end.1
            )
            .unwrap();
        }
        self.path(&ticks, WHITE, 1.2, "none", false);
        self.end();
    }
    fn orbit(&mut self) {
        let orbit = |value: f64| {
            let angle = value * PI;
            let major = -angle.cos() * 354.;
            let minor = angle.sin() * 92.;
            (
                CENTER.0 + major * 0.900 + minor * 0.436,
                CENTER.1 - major * 0.436 + minor * 0.900,
            )
        };
        self.group(0.68, 0., 0.);
        self.curve(|value| orbit(-value * 0.24), 1., GOLD, 2., true);
        self.curve(|value| orbit(1. + value * 0.24), 1., GOLD, 2., true);
        self.end();
        let progress = 0.43 + 0.51 * ease(self.phase / 4.);
        self.curve(orbit, 1., INK, 6., false);
        self.curve(orbit, 1., WHITE, 2., true);
        self.curve(orbit, progress, GOLD, 4., false);
        self.plane(orbit, progress, 1.16, WHITE);
    }
}

fn trace(route: impl Fn(f64) -> Point, progress: f64) -> String {
    let mut data = String::new();
    for step in 0..=56 {
        let (east, south) = route(step as f64 / 56. * progress);
        let op = if step == 0 { 'M' } else { 'L' };
        write!(data, "{op}{east:.2} {south:.2}").unwrap();
    }
    data
}

pub fn draw(film: &Film, time: f64, lab: Option<Lab>) -> Frame {
    let index = film.index(time);
    let cue = &film.cues[index];
    let progress = ((time - cue.start) / (cue.end - cue.start)).clamp(0., 1.);
    let phase = cue.beat as f64 + progress;
    let mut frame = Frame {
        background: "sky",
        svg: String::with_capacity(15000),
        phase,
        time,
    };
    frame.svg.push_str("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1280 720' width='1280' height='720' stroke-linejoin='round' stroke-linecap='round'>");
    let chapter = cue.chapter;
    let globe = matches!((chapter, cue.beat), (0, _) | (4, 4..) | (5, 3..) | (7, 7..));
    if globe {
        frame.background = "earth"
    } else if chapter == 1 && cue.beat > 0
        || chapter == 6 && cue.beat < 5
        || chapter == 2 && (3..=6).contains(&cue.beat)
    {
        frame.background = "paper"
    }
    if matches!(lab, Some(Lab::Clash(_))) {
        frame.background = "paper";
    }
    if frame.background != "paper" {
        frame.stars()
    }
    if globe {
        frame.rings(CENTER, RADIUS + 12.);
        frame.circle(CENTER, RADIUS, "#97e0eb", 1.7, "none");
    }
    match (chapter, lab) {
        (0, _) => {
            frame.orbit();
            frame.text((67., 318.), 155, "d", WHITE, "Axioms");
            frame.text((80., 399.), 48, "di", GOLD, "Where math begins");
            if cue.beat > 0 {
                frame.reveal(1.);
                frame.text((83., 494.), 30, "", WHITE, "Can one triangle have");
                frame.text((83., 535.), 30, "b", WHITE, "three right angles?");
                frame.end();
            }
        }
        (_, Some(Lab::Flights(back))) => frame.airline(7, Some(back)),
        (_, Some(Lab::Angle(angle))) => frame.sphere(9, Some(angle)),
        (_, Some(Lab::Clash(mask))) => frame.conflict(4, Some(mask)),
        (1, _) if cue.beat == 0 => frame.definition(),
        (1, _) => frame.airline(cue.beat, None),
        (2, _) => frame.origins(cue.beat),
        (3, _) => frame.sets(cue.beat),
        (4, _) if cue.beat < 4 => frame.flat(cue.beat),
        (4, _) => frame.sphere(cue.beat, None),
        (5, _) => frame.models(cue.beat),
        (6, _) => frame.conflict(cue.beat, None),
        (7, _) => frame.limits(cue.beat),
        _ => unreachable!(),
    }
    if lab.is_none() {
        let fade_in = if chapter == 0 {
            1.
        } else {
            ease((time - film.start(chapter)) * 3.)
        };
        let fade_out = ease((film.start(chapter + 1) - time) * 3.5);
        let shade = 1. - fade_in.min(fade_out);
        if shade > 0. {
            write!(
                frame.svg,
                "<rect width='1280' height='720' opacity='{shade}' fill='#070f21'/>"
            )
            .unwrap();
        }
    }
    frame.svg.push_str("</svg>");
    frame
}
