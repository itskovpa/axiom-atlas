use super::*;

pub fn light(row: usize, col: usize, design: usize) -> bool {
    let seed = design & 31;
    let address = 17 * row + 37 * col + seed * 79 + 23;
    let on = (address * address + 13 * row + col * 5 + seed) % 29 < 14;
    on ^ (row == col && design & (1 << (5 + row)) != 0)
}

impl Frame {
    fn lamp(&mut self, center: Point, size: f64, on: bool) {
        self.place(center, size / 100., 0.);
        self.path(
            "M0 -110V-75M-30 -47L0 -78L30 -47V43L0 74L-30 43Z",
            BRASS,
            3.,
            if on { PEARL } else { NIGHT },
            false,
        );
        if on {
            self.glow((0., 0.), 94.);
        }
        self.path(
            "M-30 -47H30M-30 43H30M-16 -47V43M16 -47V43M0 74V97M-4 94H4",
            SUN,
            3.,
            "none",
            false,
        );
        self.jewel((0., 0.), 12., on);
        self.end();
    }
    pub(super) fn switches(&mut self, beat: usize, lab: Option<usize>) {
        let progress = self.motion();
        if beat <= 1 || beat == 8 {
            let total = if beat == 8 { 11 } else { 3 };
            self.headline(
                ["The windows", "A design is a set", "An endless row"][beat.min(2)],
                match beat {
                    0 => "How do we gather every possible cut?",
                    1 => "Lamps 1 and 3 are on:  { 1, 3 }",
                    _ => "Can a numbered list hold every pattern?",
                },
            );
            for index in 0..total {
                let east = 640.
                    + (index as f64 - (total - 1) as f64 / 2.)
                        * if total == 3 { 282. } else { 96. };
                let scale = if total == 3 { 161. } else { 85. };
                let drop = if beat == 0 {
                    (1. - ease(self.phase * 2.9 - index as f64 * 0.52)) * 75.
                } else {
                    0.
                };
                let pos = (east, 310. + drop + 6. * (self.time + index as f64).sin());
                self.lamp(
                    pos,
                    scale,
                    if total == 3 {
                        index != 1
                    } else {
                        light(0, index, 2)
                    },
                );
                self.label((east, 511.), 30, IVORY, &(index + 1).to_string());
            }
            return;
        }
        if beat >= 6 {
            self.headline(
                if beat == 6 {
                    "Subsets of the rationals"
                } else {
                    "Keep only the cuts"
                },
                if beat == 6 {
                    "A few fractions, from smallest to largest."
                } else {
                    "A set of sets becomes the real line."
                },
            );
            for row in 0..6 {
                let cut = row % 2 == 0;
                let down = 184.
                    + row as f64 * 60.
                    + if beat == 7 && cut {
                        (row as f64 - 1.6) * 19. * progress
                    } else {
                        0.
                    };
                self.group(if beat == 7 && !cut { 1. - progress } else { 1. }, 0., 0.);
                for col in 0..16 {
                    self.jewel(
                        (210. + col as f64 * 48., down),
                        11.,
                        if cut {
                            col < 4 + row * 2
                        } else {
                            light(row, col, 2)
                        },
                    );
                }
                self.label(
                    (1043., down + 10.),
                    28,
                    if cut { ICE } else { ROSE },
                    if cut { "Possible cut" } else { "Has gaps" },
                );
                self.end();
            }
            return;
        }
        let count = lab.unwrap_or(if beat >= 4 { 4 } else { 3 });
        let total = 1usize << count;
        self.headline(
            if beat >= 5 {
                "Power set"
            } else {
                "The lighting catalogue"
            },
            &match (beat, lab) {
                (2, None) => "Include the empty set and the whole set.".into(),
                (3, None) => "2 × 2 × 2  =  8 designs".into(),
                (4, None) => "Every old design has a twin.  8 × 2  =  16".into(),
                _ => format!(
                    "{} switch{}   ·   {} possible designs",
                    count,
                    if count == 1 { "" } else { "es" },
                    total
                ),
            },
        );
        let across = match count {
            1 => 1,
            2 | 3 => 2,
            4 | 5 => 4,
            _ => 8,
        };
        let rows = total / across;
        let spacing = (1010. / across as f64 / (count as f64 + 1.))
            .min(162.)
            .min(309. / rows as f64);
        for mask in 0..total {
            let col = mask / rows;
            let row = mask % rows;
            let down = 330. + (row as f64 - (rows - 1) as f64 / 2.) * (380. / rows as f64);
            let east = 640. + (col as f64 - (across - 1) as f64 / 2.) * 1010. / across as f64;
            let opacity = if lab.is_none() && beat == 2 && mask != 0 && mask != total - 1 {
                ease(self.phase * 2.3 - 0.8)
            } else if lab.is_none() && beat == 4 && mask >= 8 {
                progress
            } else {
                1.
            };
            self.group(opacity, 0., 0.);
            self.line(
                (east - (count - 1) as f64 * spacing / 2., down),
                (east + (count - 1) as f64 * spacing / 2., down),
                "#638da5",
                1.8,
            );
            for bit in 0..count {
                let pos = (
                    east + (bit as f64 - (count - 1) as f64 / 2.) * spacing,
                    down,
                );
                self.jewel(pos, spacing * 0.29, mask & (1 << bit) != 0);
            }
            self.end();
        }
    }
    pub(super) fn diagonal(&mut self, beat: usize, seed: usize) {
        let progress = self.motion();
        if beat <= 6 {
            self.headline(
                match beat {
                    0 | 1 => "A list of every design?",
                    2 | 3 => "Do the opposite",
                    _ => "Cantor’s diagonal",
                },
                [
                    "Each row is one infinite design.",
                    "Only the first six switches of six rows are shown.",
                    "Row 1: change lamp 1.",
                    "Row 2: change lamp 2.",
                    "Each row differs at its circled lamp.",
                    "Check the lamp with the same number as the row.",
                    "No numbered list can be complete.",
                ][beat],
            );
            let active = match beat {
                0 | 1 => 0,
                2 => 1,
                3 => 2,
                4 => 2 + (progress * 4.) as usize,
                _ => 6,
            };
            for row in 0..6 {
                let down = 156. + row as f64 * 52.;
                self.label((279., down + 10.), 28, IVORY, &format!("Row {}", row + 1));
                for col in 0..6 {
                    let pos = (412. + col as f64 * 112., down);
                    self.jewel(pos, 15., light(row, col, seed));
                    if row == col && col < active {
                        self.circle(pos, 24., ICE, 3., "none");
                        let dest = (pos.0, 508.);
                        let amount = if (beat == 2 && col == 0) || (beat == 3 && col == 1) {
                            progress
                        } else {
                            1.
                        };
                        self.path(
                            &format!("M{} {}V{}", pos.0, pos.1 + 25., dest.1 - 26.),
                            ICE,
                            1.6,
                            "none",
                            true,
                        );
                        self.jewel(lerp(pos, dest, amount), 18., !light(row, col, seed));
                        self.circle(dest, 25., ICE, 2., "none");
                    }
                }
                self.label((1062., down + 5.), 28, IVORY, "...");
            }
            if active > 0 {
                self.label((274., 517.), 30, ICE, "New row");
                self.label((1062., 517.), 28, IVORY, "...");
            }
        } else {
            self.headline(
                if beat == 10 {
                    "No final infinity"
                } else {
                    "The missing entry"
                },
                [
                    "Keep an address only if its own entry leaves it out.",
                    "Could this collection be on the list?",
                    "Either answer reverses itself.",
                    "Any set is smaller than its power set.",
                ][beat - 7],
            );
            if beat == 10 {
                self.tower_layers(6, progress);
                return;
            }
            self.label((640., 192.), 40, IVORY, "Is its own address inside?");
            for (index, title) in ["Yes, inside", "No, outside"].iter().enumerate() {
                let east = 349. + index as f64 * 582.;
                self.circle(
                    (east, 365.),
                    141.,
                    if index == 0 { SUN } else { ICE },
                    3.,
                    "url(#pool)",
                );
                self.label((east, 376.), 36, IVORY, title);
            }
            if beat >= 8 {
                self.path(
                    "M503 327H777L754 312M777 327L754 342M777 403H503L526 388M503 403L526 418",
                    ROSE,
                    4.,
                    "none",
                    false,
                );
                self.glow((503. + 274. * progress, 327.), 35.);
                self.glow((777. - 274. * progress, 403.), 35.);
            }
        }
    }
    fn tower_layers(&mut self, count: usize, amount: f64) {
        for index in 0..count {
            let depth = index as f64;
            let center = (640., 495. - depth * 59.);
            let radius = 109. + 40. * depth;
            let spin = self.time * 0.13 + depth * 0.4;
            self.group(ease(amount * 7. + 1. - depth), 0., 0.);
            let mut path = String::new();
            for spoke in 0..=32 {
                let angle = spin + spoke as f64 * TAU / 32.;
                let pos = (
                    center.0 + radius * angle.cos(),
                    center.1 + radius * 0.154 * angle.sin(),
                );
                write!(
                    path,
                    "{}{:.1} {:.1}",
                    if spoke == 0 { "M" } else { "L" },
                    pos.0,
                    pos.1
                )
                .unwrap();
            }
            self.path(
                &path,
                if index % 2 == 0 { ICE } else { SUN },
                2.4,
                "url(#pool)",
                false,
            );
            for spoke in 0..(12 + index * 6) {
                let angle = spin + spoke as f64 * TAU / (12 + index * 6) as f64;
                let pos = (
                    center.0 + radius * angle.cos(),
                    center.1 + radius * 0.154 * angle.sin(),
                );
                self.circle(pos, 3.8, "none", 0., IVORY);
            }
            self.glow(
                (
                    center.0 + radius * spin.cos(),
                    center.1 + radius * 0.154 * spin.sin(),
                ),
                37.,
            );
            self.end();
        }
    }
    pub(super) fn tower(&mut self, beat: usize) {
        let progress = self.motion();
        self.headline(
            match beat {
                0..=2 => "A tower of infinities",
                3 => "The missing container",
                4 | 5 => "Replacement",
                6 => "Union",
                _ => "Beyond every numbered floor",
            },
            [
                "Start with the naturals. Repeat the power set.",
                "Floor 0, floor 1, floor 2, ...",
                "Do all the floors form a set?",
                "Filtering needs a set to start from.",
                "One output per input. Collect the outputs.",
                "Each number gives us one floor.",
                "Combine the contents of all the floors.",
                "Take the power set of the union.",
                "No numbered floor can hold all these sizes.",
            ][beat],
        );
        if (4..=5).contains(&beat) {
            for index in 0..5 {
                let down = 170. + index as f64 * 76.;
                self.label((315., down + 11.), 37, ICE, &index.to_string());
                self.line((380., down), (833., down), SUN, 2.);
                self.jewel(
                    (
                        380. + 453. * ease(progress * 1.6 - index as f64 * 0.14),
                        down,
                    ),
                    12.,
                    true,
                );
                self.label((953., down + 11.), 34, IVORY, &format!("Floor {index}"));
            }
            self.label((315., 533.), 30, ICE, "...");
            self.label((953., 533.), 30, IVORY, "...");
        } else {
            self.tower_layers(6, if beat == 0 { progress } else { 1. });
            if beat >= 6 {
                self.path(
                    "M202 158H178V526H202 M1078 158H1102V526H1078",
                    SUN,
                    4.,
                    "none",
                    false,
                );
            }
            if beat >= 7 {
                self.group(if beat == 7 { progress } else { 1. }, 0., 0.);
                self.path("M151 128H1129V541H151Z", ICE, 3., "none", false);
                self.end();
            }
        }
    }
    fn graph(&mut self, east: f64, cycle: bool) {
        self.place((east, 331.), 1., 0.);
        if cycle {
            self.path("M-101 -36Q0 -158 101 -36L79 -39M101 -36L102 -61M101 36Q0 158 -101 36L-79 39M-101 36L-102 61",ICE,5.,"none",false);
            self.jewel((-120., 0.), 37., true);
            self.jewel((120., 0.), 37., true);
            let part = (self.time * 0.42).fract();
            for side in [-1., 1.] {
                self.glow(
                    (
                        side * (202. * part - 101.),
                        side * (-36. - 244. * part * (1. - part)),
                    ),
                    27.,
                );
            }
        } else {
            self.path(
                "M-35 33C-256 -193 256 -193 35 33V5M35 33L61 28",
                ICE,
                5.,
                "none",
                false,
            );
            self.jewel((0., 59.), 38., true);
            let part = (self.time * 0.35).fract();
            let first = lerp((-35., 33.), (-256., -193.), part);
            let second = lerp((-256., -193.), (256., -193.), part);
            let third = lerp((256., -193.), (35., 33.), part);
            self.glow(
                lerp(lerp(first, second, part), lerp(second, third, part), part),
                30.,
            );
        }
        self.end();
    }
    pub(super) fn loops(&mut self, beat: usize, lab: Option<usize>) {
        let progress = self.motion();
        let alternative = lab.map_or(beat >= 5, |value| value == 1);
        self.headline(
            if beat == 0 {
                "A room inside itself?"
            } else if !alternative {
                "Foundation"
            } else if beat < 8 || lab.is_some() {
                "Anti-foundation: allow loops"
            } else {
                "Matching every move"
            },
            if lab.is_some() {
                if alternative {
                    "Both pictures name the same set:  X = { X }."
                } else {
                    "Neither loop is allowed."
                }
            } else {
                [
                    "Arrows mean “contains”.",
                    "Find a member that contains none of this group.",
                    "The last room contains none of this family.",
                    "In each loop, every room contains a room in the group.",
                    "Dropping a ban does not require a loop.",
                    "Each dot stands for a set. An arrow means “contains”.",
                    "X  =  { X }",
                    "One dot. Two dots. Different sets?",
                    "Every move can be matched both ways.",
                    "Both starting dots describe the same set.",
                ][beat]
            },
        );
        if beat == 1 || beat == 2 {
            self.path(
                "M237 335A403 165 0 1 0 1043 335A403 165 0 1 0 237 335Z",
                BRASS,
                3.,
                "none",
                true,
            );
            for east in [367., 640., 913.] {
                self.jewel((east, 335.), 37., true);
                if east < 900. {
                    self.path(
                        &format!("M{} 335h175l-21 -15m21 15l-21 15", east + 49.),
                        ICE,
                        4.,
                        "none",
                        false,
                    );
                }
            }
            self.circle((913., 335.), 54. + 11. * progress, ICE, 3., "none");
        } else if matches!(beat, 0 | 6) {
            self.graph(640., false);
        } else if beat == 8 {
            for (row, title) in ["Loop", "Cycle"].iter().enumerate() {
                let down = 235. + row as f64 * 188.;
                self.label((183., down + 10.), 32, IVORY, title);
                for index in 0..6 {
                    let east = 338. + 145. * index as f64;
                    self.group(ease(progress * 6. + 1. - index as f64), 0., 0.);
                    if index > 0 {
                        self.line((east - 107., down), (east - 38., down), SUN, 2.);
                    }
                    self.circle((east, down), 37., ICE, 2., NIGHT);
                    self.label(
                        (east, down + 10.),
                        30,
                        IVORY,
                        if row == 0 {
                            "X"
                        } else if index % 2 == 0 {
                            "A"
                        } else {
                            "B"
                        },
                    );
                    if row == 1 {
                        self.path(&format!("M{east} 275V383"), ICE, 2., "none", true);
                    }
                    self.end();
                }
            }
        } else {
            self.graph(342., false);
            self.graph(938., true);
            self.label((342., 503.), 30, IVORY, "One dot");
            self.label((938., 503.), 30, IVORY, "Two dots");
            if (!alternative && beat == 3) || lab == Some(0) {
                for east in [342., 938.] {
                    self.line((east - 140., 456.), (east + 140., 179.), ROSE, 7.);
                }
            } else {
                self.label((640., 358.), 76, SUN, if beat == 9 { "=" } else { "?" });
            }
        }
    }
    pub(super) fn keys(&mut self, beat: usize) {
        let progress = self.motion();
        self.headline(
            match beat {
                0..=3 => "One key per room",
                4 => "Choice",
                5..=7 => "Building every arrow",
                _ => "Infinite, but no endless list?",
            },
            [
                "Every room has at least one key.",
                "Three rooms. Three choices.",
                "A rule works here: pick the least label.",
                "No labels. No given ordering.",
                "A selection exists, even without a recipe.",
                "A basis gives each arrow a unique set of instructions.",
                "Across and up: just one pair of numbers for each move.",
                "Each claim implies the other.",
                "Without Choice, some infinite sets may have no endless list.",
                "You cannot even list different members forever.",
            ][beat],
        );
        if beat < 5 {
            let total = if beat < 2 { 3 } else { 5 };
            for room in 0..total {
                let east = 640. + (room as f64 - (total - 1) as f64 / 2.) * 207.;
                self.path(
                    &format!("M{} 493v-236q0 -64 87 -99q87 35 87 99v236Z", east - 87.),
                    BRASS,
                    2.4,
                    "url(#pool)",
                    false,
                );
                let selected = [2, 0, 1, 2, 1][room];
                for item in 0..3 {
                    let down = 271. + item as f64 * 82.;
                    let active =
                        beat != 0 && beat != 3 && item == selected && progress * 5.2 > room as f64;
                    if active {
                        self.glow((east, down), 67.);
                    }
                    self.place((east - 39., down), 1., 0.);
                    let color = if active { SUN } else { IVORY };
                    self.circle((0., 0.), 16., color, 5., "none");
                    self.path("M16 0H63V13M48 0V10", color, 5., "none", false);
                    if beat == 2 {
                        self.label(
                            (98., 9.),
                            24,
                            ICE,
                            &((item + 3 - selected) % 3 + 1 + room).to_string(),
                        );
                    }
                    self.end();
                }
            }
        } else if beat <= 7 {
            for row in 0..=6 {
                self.line(
                    (306., 145. + row as f64 * 60.),
                    (966., 145. + row as f64 * 60.),
                    "#4a6687",
                    1.3,
                );
            }
            for col in 0..=11 {
                self.line(
                    (306. + col as f64 * 60., 145.),
                    (306. + col as f64 * 60., 505.),
                    "#4a6687",
                    1.3,
                );
            }
            let end = (846., 205.);
            self.path(
                "M426 445H846L824 430M846 445L824 460",
                ICE,
                5.,
                "none",
                false,
            );
            self.path(
                "M846 445V205L831 228M846 205L861 228",
                SUN,
                5.,
                "none",
                false,
            );
            let destination = lerp((426., 445.), end, if beat == 6 { progress } else { 1. });
            self.line((426., 445.), destination, IVORY, 5.);
            self.jewel(destination, 13., true);
            self.label((640., 487.), 30, ICE, "7 across");
            self.label((936., 332.), 30, SUN, "4 up");
        } else {
            for index in 0..275 {
                let seed = index as f64;
                let radius = (seed / 275.).sqrt();
                let angle = seed * 2.39996 + self.time * 0.052;
                let pos = (
                    640. + 466. * radius * angle.cos(),
                    330. + 185. * radius * angle.sin(),
                );
                self.circle(
                    pos,
                    2. + radius * 3.,
                    "none",
                    0.,
                    if index % 2 == 0 { ICE } else { SUN },
                );
            }
            self.circle(MID, 86., BRASS, 2., NIGHT);
            self.label((640., 353.), 59, IVORY, "?");
        }
    }
    pub(super) fn continuum(&mut self, beat: usize) {
        let progress = self.motion();
        if beat <= 4 {
            self.headline(
                if beat == 4 {
                    "Cantor–Bernstein"
                } else {
                    "Lights and lengths"
                },
                [
                    "As many patterns as points on the line.",
                    "A cut determines a unique pattern.",
                    "Off: left third. On: right third.",
                    "The first disagreement opens a permanent gap.",
                    "If each fits inside the other, we can pair them exactly.",
                ][beat],
            );
            for index in 0..7 {
                self.jewel((313. + 109. * index as f64, 190.), 22., light(1, index, 5));
            }
            if beat == 2 || beat == 3 {
                for row in 0..=5 {
                    self.group(ease(progress * 6.2 + 1. - row as f64), 0., 0.);
                    let width = 972. / 3f64.powi(row);
                    for index in 0..(1 << row) {
                        let mut left = 154.;
                        let mut chosen = true;
                        for level in 0..row {
                            let right = (index >> level) & 1 == 1;
                            if right {
                                left += 1944. / 3f64.powi(level + 1);
                            }
                            chosen &= right == light(1, level as usize, 5);
                        }
                        let down = 261. + row as f64 * 49.;
                        self.path(
                            &format!("M{left} {down}h{width}v18h-{}Z", width),
                            "none",
                            0.,
                            if chosen { SUN } else { AQUA },
                            false,
                        );
                        if chosen {
                            self.glow((left + width / 2., down + 9.), 26.);
                        }
                    }
                    self.end();
                }
            } else {
                self.line((197., 453.), (1083., 453.), ICE, 5.);
                for index in 0..=50 {
                    let east = 197. + 17.72 * index as f64;
                    self.line((east, 453.), (east, 472.), ICE, 2.);
                }
                self.path(
                    "M425 409V260L409 281M425 260L441 281",
                    IVORY,
                    4.,
                    "none",
                    false,
                );
                if beat != 1 {
                    self.path(
                        "M855 260V409L839 388M855 409L871 388",
                        IVORY,
                        4.,
                        "none",
                        false,
                    );
                }
                self.label(
                    (640., 348.),
                    36,
                    SUN,
                    if beat == 1 {
                        "Cut to lights"
                    } else {
                        "Same size"
                    },
                );
            }
            return;
        }
        self.headline(
            match beat {
                5 => "An infinity in between?",
                6 => "Continuum hypothesis",
                7 => "Gödel: no gap required",
                8 => "Cohen: a gap is possible",
                _ => "Two answers, two rule books",
            },
            [
                "Is the real line the next size up?",
                "No size in between.",
                "If ZFC has no contradiction, adding “no” keeps it that way.",
                "If ZFC has no contradiction, adding “yes” also works.",
                "No known contradiction in ZFC. That is not a proof.",
                "If ZFC has no contradiction, it forces neither answer.",
            ][beat - 5],
        );
        for row in 0..if beat >= 8 { 2 } else { 1 } {
            let down = if beat >= 8 {
                239. + row as f64 * 204.
            } else {
                334.
            };
            self.group(if row == 1 && beat == 8 { progress } else { 1. }, 0., 0.);
            self.label(
                (201., down + 9.),
                32,
                if row == 0 { ICE } else { LILAC },
                if beat == 5 {
                    "ZFC"
                } else if row == 0 {
                    "No gap"
                } else {
                    "A gap"
                },
            );
            self.line((415., down), (1054., down), IVORY, 2.);
            for (index, title) in ["Staircase", "Line"].iter().enumerate() {
                let east = 415. + index as f64 * 639.;
                self.jewel((east, down), 29., true);
                self.label((east, down + 74.), 32, IVORY, title);
            }
            if row == 1 || beat == 5 {
                self.circle((729., down), 23., LILAC, 3., NIGHT);
                self.label(
                    (729., down + 10.),
                    32,
                    LILAC,
                    if beat == 5 { "?" } else { "" },
                );
                self.label(
                    (729., down + 74.),
                    30,
                    LILAC,
                    if beat == 5 {
                        "In between?"
                    } else {
                        "Next size"
                    },
                );
            } else {
                self.label((729., down - 25.), 31, ICE, "Next size");
            }
            self.end();
        }
    }
}
