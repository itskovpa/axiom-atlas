use super::*;

impl Frame {
    fn orb(&mut self, center: Point, radius: f64, name: &str) {
        self.circle(center, radius, BRASS, 3., "url(#pool)");
        self.circle(center, radius * 0.92, "#639cb7", 1., "none");
        self.jewel(
            point(center, radius, self.time * 0.53 + center.0 * 0.019),
            radius.min(110.) * 0.063,
            true,
        );
        self.label(
            (center.0, center.1 + radius * 0.31),
            (radius * 0.86) as u32,
            IVORY,
            name,
        );
    }
    pub(super) fn empty(&mut self, beat: usize) {
        let progress = self.motion();
        let title = match beat {
            0 | 1 => "Empty set",
            2 => "Two empty sets?",
            3 | 4 => "Extensionality",
            5 => "Our first theorem",
            6..=7 => "Pairing",
            8 => "A set with one member",
            _ => "A number made of numbers",
        };
        let detail = [
            "Ignore the walls. What’s inside?",
            "0  =  {  }     The braces hold no members.",
            "Can you tell them apart?",
            "Same members, same set.",
            "They contain exactly the same things: nothing.",
            "There is exactly one empty set.",
            "Given a and b, form { a, b }.",
            "{ 0, 0 }  =  { 0 }",
            "0  =  {  }                       1  =  { 0 }",
            "2  =  { 0, 1 }",
            "0  =  {  }           1  =  { 0 }           2  =  { 0, 1 }",
        ][beat];
        self.headline(title, detail);
        match beat {
            0 | 1 | 5 => {
                if beat == 0 {
                    self.group(1. - progress, 0., 0.);
                    self.square(MID, 337., 0., TILE);
                    self.end();
                }
                self.orb(MID, if beat == 0 { 157. * progress } else { 157. }, "");
                if beat == 5 {
                    self.label((295., 351.), 40, ICE, "Exists");
                    self.label((985., 351.), 40, ICE, "Unique");
                }
            }
            2..=4 => {
                let gap = 279.
                    * match beat {
                        2 => progress,
                        4 => 1. - progress,
                        _ => 1.,
                    };
                for side in [-1., 1.] {
                    self.orb((640. + side * gap, 338.), 147., "");
                }
                if beat != 4 {
                    self.label((640., 358.), 65, SUN, if beat == 2 { "?" } else { "=" });
                }
            }
            6 | 7 | 9 => {
                self.circle(MID, 183., BRASS, 3., "none");
                for index in 0..2 {
                    let spread = if beat == 7 { 1. - progress } else { 1. };
                    let space = if beat == 6 {
                        290. - 210. * progress
                    } else {
                        80.
                    };
                    self.orb(
                        (640. + (index as f64 * 2. - 1.) * space * spread, 339.),
                        67.,
                        match beat {
                            6 => ["a", "b"][index],
                            7 => "0",
                            _ => ["0", "1"][index],
                        },
                    );
                }
            }
            _ => {
                let total = if beat == 8 { 2 } else { 3 };
                for index in 0..total {
                    let center = (
                        640. + (index as f64 - (total - 1) as f64 / 2.)
                            * if total == 2 { 520. } else { 365. },
                        338.,
                    );
                    self.orb(center, 149., "");
                    for child in 0..index {
                        self.orb(
                            (
                                center.0
                                    + if index == 1 {
                                        0.
                                    } else {
                                        59. * (child as f64 * 2. - 1.)
                                    },
                                338.,
                            ),
                            if index == 1 { 75. } else { 51. },
                            &child.to_string(),
                        );
                    }
                }
            }
        }
    }
    pub(super) fn steps(&mut self, beat: usize) {
        let progress = self.motion();
        self.headline(
            match beat {
                0 => "Wrap the old number",
                1 | 2 => "Union",
                3 => "The next number",
                4 | 5 => "As far as you like",
                6 | 7 => "Infinity",
                8..=10 => "Separation",
                11 => "Addition is a walk",
                _ => "Multiplication repeats the walk",
            },
            [
                "2  =  { 0, 1 }                 { 2 }",
                "Collect every member of either box.",
                "{ 0, 1 }  combined with  { 2 }  =  { 0, 1, 2 }",
                "Keep 0 and 1, then add 2 itself. Now you have 3.",
                "One more step is always possible.",
                "Stop after any number of steps. One more is possible.",
                "Zero is in. The next step is always in.",
                "What if there are extras?",
                "Filter a set you already have.",
                "Keep what every such set must contain.",
                "The natural numbers: 0, 1, 2, 3, ...",
                "2  +  3  =  ?",
                "0  +  2  +  2  +  2  =  6",
            ][beat],
        );
        if beat <= 3 {
            let merge = match beat {
                0 => 0.,
                1 => progress,
                _ => 1.,
            };
            if beat == 1 {
                self.circle(MID, 209., BRASS, 3., "none");
            }
            self.group(1. - merge, 0., 0.);
            self.circle((435., 339.), 152., ICE, 3., "none");
            self.circle((902., 339.), 152., ICE, 3., "none");
            self.end();
            if beat >= 2 {
                self.orb(MID, 187., "");
            }
            for index in 0..3 {
                let pos = lerp(
                    ([369., 501., 902.][index], 339.),
                    point(
                        MID,
                        98.,
                        index as f64 * TAU / 3. - PI / 2. + self.time * 0.12,
                    ),
                    merge,
                );
                self.orb(pos, 56., &index.to_string());
            }
            if beat == 3 {
                self.label((975., 366.), 75, ICE, "=  3");
            }
            return;
        }
        if beat <= 6 {
            let cycle = if beat == 4 { progress * 3. } else { 0. };
            for step in (0..27).rev() {
                let depth = step as f64 - cycle.fract();
                let scale = 0.86f64.powf(depth);
                let center = (870. - 615. * scale, 179. + 304. * scale);
                self.place(center, scale, 0.);
                self.path("M-154 0L-77 -42H190L147 0Z", SUN, 2., TILE, false);
                self.path("M-154 0H147V36H-154Z", SUN, 1., NIGHT, false);
                if step < 8 {
                    self.label(
                        (0., 28.),
                        29,
                        IVORY,
                        &format!("{}", step + cycle.floor() as usize),
                    );
                }
                self.end();
            }
            self.glow((870., 179.), if beat == 6 { 155. * progress } else { 56. });
            if beat == 5 {
                self.label((963., 361.), 35, SUN, "1,000,000");
                self.label((963., 413.), 35, IVORY, "then stop");
            }
            if beat == 6 {
                self.label((991., 416.), 37, ICE, "No last step");
            }
            return;
        }
        let place = |step: f64| (214. + step * 120., 433. - step * 25.);
        if beat < 11 {
            for (index, title) in ["extra", "extra", "extra"].iter().enumerate() {
                let opacity = match beat {
                    7 => progress,
                    8 => 1.,
                    9 => 1. - progress,
                    _ => 0.,
                };
                self.group(opacity, 0., -50. * (1. - opacity));
                self.label(
                    (345. + 293. * index as f64, [212., 222., 443.][index]),
                    36,
                    ROSE,
                    title,
                );
                self.end();
            }
        }
        for step in 0..8 {
            let pos = place(step as f64);
            self.square(pos, 88., 0., if step % 2 == 0 { TILE } else { "#70467c" });
            self.circle(pos, 30., SUN, 2., NIGHT);
            self.label((pos.0, pos.1 + 11.), 32, IVORY, &step.to_string());
        }
        self.label((1164., 240.), 46, IVORY, "...");
        if beat >= 11 {
            let distance = 3. * progress;
            let stride = if beat == 11 { 1. } else { 2. };
            let start = if beat == 11 { 2. } else { 0. };
            let pos = place(start + stride * distance);
            let bounce = (distance * PI).sin().abs() * 80.;
            self.jewel((pos.0, pos.1 - 78. - bounce), 20., true);
            for jump in 0..3 {
                let done = (distance - jump as f64).clamp(0., 1.);
                self.curve(
                    |fraction| {
                        let current = place(start + stride * (jump as f64 + fraction));
                        (current.0, current.1 - 78. - 80. * (fraction * PI).sin())
                    },
                    done,
                    SUN,
                    3.,
                    false,
                );
            }
        }
    }
    pub(super) fn ledger(&mut self, beat: usize) {
        let progress = self.motion();
        self.headline(
            match beat {
                0..=2 => "Tiles on the books",
                3 => "Cross and add",
                4 | 5 => "One balance, many accounts",
                6 => "Cut the same tile two ways",
                7 | 8 => "Cross and multiply",
                _ => "An ordered pair",
            },
            [
                "Two tiles in hand. Five owed.",
                "( 2, 5 )",
                "Different accounts, same balance.",
                "2 + 7  =  4 + 5",
                "( 2, 5 )  and  ( 4, 7 )  both represent  −3",
                "The entire bundle is the number.",
                "1 / 2   =   2 / 4",
                "The second entry must be positive.",
                "1 × 4  =  2 × 2",
                "( a, b )  =  { { a }, { a, b } }",
                "The package with just one entry marks what comes first.",
            ][beat],
        );
        match beat {
            0..=2 => {
                for (index, name) in ["In hand", "Owed"].iter().enumerate() {
                    let east = 396. + index as f64 * 490.;
                    self.label((east, 193.), 39, if index == 0 { ICE } else { ROSE }, name);
                    for row in 0..if beat == 2 { 2 } else { 1 } {
                        let number = 2 + index * 3 + row * 2;
                        let down = if beat == 2 {
                            295. + row as f64 * 165.
                        } else {
                            350.
                        };
                        self.group(if row == 1 { progress } else { 1. }, 0., 0.);
                        for item in 0..number {
                            self.square(
                                (east + (item as f64 - (number - 1) as f64 / 2.) * 60., down),
                                51.,
                                0.,
                                if index == 0 { TILE } else { "#9c3952" },
                            );
                        }
                        self.label((east, down + 72.), 35, IVORY, &number.to_string());
                        self.end();
                    }
                }
            }
            3 | 7 | 8 => {
                for (index, values) in if beat == 3 {
                    [[2, 5], [4, 7]]
                } else {
                    [[1, 2], [2, 4]]
                }
                .iter()
                .enumerate()
                {
                    let east = 417. + 446. * index as f64;
                    for (row, value) in values.iter().enumerate() {
                        let pos = if beat == 3 {
                            (417. + 446. * row as f64, 218. + index as f64 * 230.)
                        } else {
                            (east, 218. + row as f64 * 230.)
                        };
                        if pos.1 == 218. {
                            let dest = (1280. - pos.0, 448.);
                            self.line(
                                pos,
                                lerp(pos, dest, progress),
                                if pos.0 < 640. { ICE } else { SUN },
                                5.,
                            );
                        }
                        self.orb(pos, 63., &value.to_string());
                    }
                    if beat != 3 {
                        self.line((east - 80., 333.), (east + 80., 333.), IVORY, 3.);
                    }
                }
                self.circle(MID, 38., SUN, 2., NIGHT);
                self.label((640., 356.), 51, IVORY, if beat == 3 { "+" } else { "×" });
            }
            4 | 5 => {
                for index in 0..8 {
                    let pos = point((640., 326.), 1., index as f64 * TAU / 8. + self.time * 0.11);
                    let center = (640. + (pos.0 - 640.) * 404., 326. + (pos.1 - 326.) * 161.);
                    self.line(MID, center, "#976483", 1.8);
                    self.label(
                        (center.0, center.1 + 11.),
                        32,
                        IVORY,
                        &format!("( {}, {} )", index, index + 3),
                    );
                }
                self.orb(MID, 92., "−3");
            }
            6 => {
                for east in [418., 862.] {
                    self.square((east, 338.), 286., 0., TILE);
                    self.path(
                        &format!("M{east} 195h143v286h-143Z"),
                        IVORY,
                        3.,
                        NIGHT,
                        false,
                    );
                    if east > 640. {
                        self.line(
                            (east - 143., 338.),
                            (east - 143. + 286. * progress, 338.),
                            IVORY,
                            4.,
                        );
                    }
                }
                self.label((640., 355.), 57, SUN, "=");
            }
            _ => {
                self.path(
                    "M290 338A350 200 0 1 0 990 338A350 200 0 1 0 290 338Z",
                    BRASS,
                    3.,
                    "none",
                    false,
                );
                self.orb((465., 339.), 119., "");
                self.orb((775., 339.), 149., "");
                self.orb((465., 339.), 58., "a");
                self.orb((711., 339.), 54., "a");
                self.orb((839., 339.), 54., "b");
            }
        }
    }
    pub(super) fn cut(&mut self, beat: usize) {
        let progress = self.motion();
        self.headline(
            match beat {
                0 => "A thread across the floor",
                1 | 2 => "A square of area two",
                3..=7 => "Suppose a fraction works",
                8..=11 => "A cut in the number line",
                _ => "A line made of sets",
            },
            [
                "1 metre wide, 1 metre high",
                "4 half tiles  =  2 whole tiles",
                "Which fraction, squared, gives 2?",
                "A is the top number. B is the bottom. Cancel shared factors.",
                "A × A  =  2 × B × B. So A is even.",
                "Odd × odd is always odd.",
                "A = 2 × K. Divide both sides by two to get B² = 2 × K².",
                "Both even? We could still divide both by two!",
                "Describe a point by everything below it.",
                "Keep fractions below zero or with a square below 2.",
                "There’s always a closer fraction below it.",
                "This set of rationals represents the square root of 2.",
                "Collect all the cuts, not only this one.",
            ][beat],
        );
        match beat {
            0..=2 => {
                let spread = match beat {
                    0 => 0.,
                    1 => progress,
                    _ => 1.,
                };
                self.place(
                    (640. - 96. * (1. - spread), 333. - 96. * (1. - spread)),
                    1.,
                    0.,
                );
                for index in 0..4 {
                    self.place((0., 0.), 1., 90. * index as f64);
                    self.group(if index == 0 { 1. } else { spread }, 0., 0.);
                    self.square((96., 96.), 192., 0., "#343459");
                    self.group(spread, 0., 0.);
                    self.path(
                        "M0 0H192L0 192Z",
                        IVORY,
                        2.,
                        if index % 2 == 0 { TILE } else { "#984666" },
                        false,
                    );
                    self.place((58., 58.), 1., -90. * index as f64);
                    self.label((0., 13.), 34, IVORY, "½");
                    self.end();
                    self.end();
                    self.line(
                        (0., 192.),
                        lerp(
                            (0., 192.),
                            (192., 0.),
                            if beat == 0 { progress } else { 1. },
                        ),
                        SUN,
                        6.,
                    );
                    self.end();
                    self.end();
                }
                self.end();
                if beat == 0 {
                    self.label((640., 478.), 40, IVORY, "1");
                    self.label((507., 343.), 40, IVORY, "1");
                }
            }
            3..=7 => {
                let pair = match beat {
                    3 => ["A", "B"],
                    4 | 5 => ["even", "B"],
                    6 => ["2 × K", "even"],
                    _ => ["even", "even"],
                };
                self.label((347., 289.), 67, ICE, pair[0]);
                self.line((229., 334.), (465., 334.), SUN, 4.);
                self.label((347., 431.), 67, ICE, pair[1]);
                if beat == 5 {
                    for col in 0..5 {
                        for row in 0..5 {
                            self.jewel(
                                (735. + col as f64 * 61., 209. + row as f64 * 61.),
                                18.,
                                col == 4 && row == 4,
                            );
                        }
                    }
                } else {
                    let equation = [
                        "(A / B)²  =  2",
                        "A²  =  2 × B²",
                        "",
                        "4 × K² = 2 × B²",
                        "Common factor: 2",
                    ][beat - 3];
                    self.group(0.35 + progress * 0.65, 0., 20. * (1. - progress));
                    self.label(
                        (863., 352.),
                        if beat >= 6 { 46 } else { 65 },
                        if beat == 7 { ROSE } else { IVORY },
                        equation,
                    );
                    self.end();
                }
            }
            _ => {
                let root = 2f64.sqrt();
                let mark = if beat == 12 {
                    0.5 + 1.23 * progress
                } else {
                    root
                };
                let level = |value: f64| 214. + 426. * value;
                self.line((110., 342.), (1153., 342.), IVORY, 3.);
                self.line((110., 342.), (level(mark), 342.), ICE, 9.);
                for index in 0..=240 {
                    let value = index as f64 / 100. - 0.2;
                    let major = index % 10 == 0;
                    let pos = level(value);
                    self.line(
                        (pos, 342.),
                        (pos, if major { 373. } else { 352. }),
                        if value < mark { ICE } else { IVORY },
                        if major { 2. } else { 0.8 },
                    );
                }
                for index in 0..=2 {
                    self.label((level(index as f64), 430.), 39, IVORY, &index.to_string());
                }
                self.line((level(mark), 260.), (level(mark), 390.), SUN, 3.);
                self.glow((level(mark), 342.), 53.);
                self.label(
                    (level(mark), 219.),
                    41,
                    SUN,
                    if beat < 11 {
                        "?"
                    } else if beat == 11 {
                        "1.41421356..."
                    } else {
                        "a cut"
                    },
                );
                self.label((348., 286.), 33, ICE, "In the set");
                if beat == 10 {
                    let index = (progress * 4.) as usize;
                    self.label(
                        (640., 509.),
                        36,
                        IVORY,
                        ["1", "1.4", "1.41", "1.414", "1.4142"][index],
                    );
                }
            }
        }
    }
}
