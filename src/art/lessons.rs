use super::*;

fn flights(back: bool, progress: f64) -> Point {
    let direction = if back { -1. } else { 1. };
    (
        882. + direction * (progress - 0.5) * 472.,
        345. - direction * (PI * progress).sin() * 121.,
    )
}

pub fn timetable(mask: u8) -> Option<(bool, bool)> {
    for (outbound, inbound) in [(true, true), (true, false), (false, false)] {
        let paired = mask & 1 == 0 || outbound == inbound;
        let from_aspen = mask & 2 == 0 || outbound;
        let no_return = mask & 4 == 0 || !inbound;
        if paired && from_aspen && no_return {
            return Some((outbound, inbound));
        }
    }
    None
}

impl Frame {
    pub(super) fn definition(&mut self) {
        self.rings((903., 344.), 218.);
        self.heading(
            "An axiom",
            "starts here.",
            "A statement we accept|without proof in this system.",
        );
        let steps = [
            ((903., 483.), "Axiom", GOLD),
            ((903., 345.), "Proof", MINT),
            ((903., 207.), "Theorem", WHITE),
        ];
        for (index, (pos, label, color)) in steps.into_iter().enumerate() {
            let amount = ease((self.phase - index as f64 * 0.23) * 3.2);
            self.group(amount, 0., 0.);
            if index > 0 {
                let tip = pos.1 + 40.;
                self.line((903., pos.1 + 91.), (903., tip), color, 3.);
                self.line((894., tip + 9.), (903., tip), color, 3.);
                self.line((912., tip + 9.), (903., tip), color, 3.);
            }
            self.text((pos.0, pos.1 + 13.), 43, "dc", color, label);
            self.end();
        }
    }
    fn flight_map(
        &mut self,
        outbound: bool,
        inbound: bool,
        forbidden: bool,
        progress: f64,
        optional: bool,
    ) {
        for (back, active) in [(false, outbound), (true, inbound)] {
            let route = |amount| flights(back, amount);
            let color = if back { TEAL } else { INK };
            self.group(if active { 1. } else { 0.33 }, 0., 0.);
            self.curve(route, 1., color, 2.4, true);
            if active {
                let part = if back == inbound { progress } else { 1. };
                self.curve(route, part, color, 4., false);
                self.plane(
                    route,
                    0.12 + 0.65 * part,
                    0.80,
                    if back { MINT } else { GOLD },
                );
            }
            self.end();
        }
        for (port, name) in [
            (flights(false, 0.), "Aspen"),
            (flights(false, 1.), "Boston"),
        ] {
            self.circle(port, 19., INK, 2., WHITE);
            self.node(port, RED);
            self.text((port.0, port.1 + 61.), 30, "bc", INK, name);
        }
        if outbound {
            self.text((882., 187.), 26, "bc", INK, "Aspen to Boston");
        }
        if forbidden {
            self.circle((882., 466.), 30., RED, 5., WHITE);
            self.line((863., 485.), (901., 447.), RED, 5.);
            self.text(
                (882., 546.),
                28,
                "bc",
                RED,
                if inbound {
                    "Required AND forbidden"
                } else {
                    "Return forbidden"
                },
            );
        } else if optional || inbound {
            self.text(
                (882., 541.),
                27,
                "bc",
                TEAL,
                if inbound {
                    "Boston to Aspen"
                } else {
                    "No return on this schedule"
                },
            );
        }
    }
    pub(super) fn airline(&mut self, beat: usize, back: Option<bool>) {
        if let Some(inbound) = back {
            self.heading(
                "One rule,",
                "two options.",
                "Aspen to Boston is required.|Either return schedule works.",
            );
            self.flight_map(true, inbound, false, 1., true);
            return;
        }
        let (first, second, detail) = match beat {
            1 => ("A tiny", "airline", "Two airports. Two rules."),
            2 => (
                "Rule one",
                "Both ways",
                "Every direct flight must|have a direct return.",
            ),
            3 => (
                "Rule two",
                "Fly east",
                "There is a direct flight|from Aspen to Boston.",
            ),
            4 => (
                "What about",
                "the return?",
                "Is a direct flight back|guaranteed?",
            ),
            5 => (
                "The proof",
                "Yes!",
                "Rule two gives us the flight.|Rule one gives us its return.",
            ),
            6 => (
                "A theorem",
                "follows.",
                "We proved a direct flight|back must exist.",
            ),
            _ => (
                "Drop the",
                "first rule.",
                "Now a return is possible,|but not guaranteed.",
            ),
        };
        self.heading(first, second, detail);
        let progress = ease((self.phase - beat as f64) * 1.5);
        if beat == 2 {
            self.flight_map(true, true, false, progress, false);
            self.text(
                (882., 597.),
                24,
                "c",
                RED,
                "If there’s a flight out, there’s a flight back.",
            );
        } else {
            self.flight_map(
                beat >= 3,
                (5..=6).contains(&beat) || beat == 7 && progress < 0.44,
                false,
                if beat == 3 || beat == 5 { progress } else { 1. },
                beat == 7,
            );
        }
    }
    pub(super) fn origins(&mut self, beat: usize) {
        if beat < 3 {
            let (first, second, detail) = match beat {
                0 => ("Where do", "rules start?", "Notice a pattern."),
                1 => ("Counting", "passengers", "There’s always a next number."),
                _ => (
                    "Beyond",
                    "counting",
                    "Every natural number has|a successor.",
                ),
            };
            self.heading(first, second, detail);
            let count = (self.phase * 2.6).floor() as usize;
            self.rings((914., 338.), 224.);
            for index in 0..7 {
                let pos = point((914., 338.), 150., PI * 0.84 + index as f64 * 0.76);
                let active = index <= count;
                self.circle(pos, 32., MINT, 2., if active { MINT } else { INK });
                self.text(
                    (pos.0, pos.1 + 10.),
                    28,
                    "bc",
                    if active { INK } else { DIM },
                    &index.to_string(),
                );
            }
            self.text(
                (914., 365.),
                69,
                "dc",
                GOLD,
                if beat == 2 { "n + 1" } else { "+ 1" },
            );
            self.star(point((914., 338.), 150., PI * 0.84 + 7. * 0.76), 20., GOLD);
            return;
        }
        if beat == 3 {
            self.heading(
                "Measuring",
                "land",
                "A practical reason to study|points, lines and angles.",
            );
            let corners = [
                (715., 213.),
                (1070., 157.),
                (1172., 443.),
                (857., 550.),
                (681., 394.),
            ];
            for (index, corner) in corners.into_iter().enumerate() {
                let next = corners[(index + 1) % corners.len()];
                let amount = ease((self.phase - 3.) * 6. - index as f64);
                self.line(corner, lerp(corner, next, amount), TEAL, 4.);
                self.node(corner, RED);
            }
            self.reveal(3.65);
            self.line(corners[0], corners[3], TEAL, 1.8);
            self.line(corners[1], corners[3], TEAL, 1.8);
            self.end();
        } else if beat == 5 {
            self.heading(
                "Postulate",
                "one",
                "Any two distinct points can|be joined by a straight segment.",
            );
            let start = (687., 457.);
            let end = (1137., 212.);
            self.line(
                start,
                lerp(start, end, ease((self.phase - 5.22) * 2.)),
                TEAL,
                5.,
            );
            self.node(start, RED);
            self.node(end, RED);
            self.text((658., 510.), 46, "di", INK, "A");
            self.text((1144., 191.), 46, "di", INK, "B");
        } else {
            self.heading(
                "Euclid’s",
                "Elements",
                if beat == 4 {
                    "Around 300 BCE|Five geometric postulates|plus common notions."
                } else {
                    "Five for this book.|Not five for all of math."
                },
            );
            for (index, label) in [
                "Join two points",
                "Extend a segment",
                "Draw a circle",
                "Compare right angles",
                "When lines meet",
            ]
            .into_iter()
            .enumerate()
            {
                let top = 180. + index as f64 * 89.;
                self.reveal(4. + index as f64 * 0.12);
                self.text((637., top), 41, "di", RED, &(index + 1).to_string());
                self.text((704., top), 34, "b", INK, label);
                self.line((636., top + 26.), (1167., top + 26.), TEAL, 1.);
                self.end();
            }
        }
    }
    pub(super) fn sets(&mut self, beat: usize) {
        let (first, second, detail) = match beat {
            0 => ("How many", "axioms?", "It depends on the system."),
            1 => (
                "Same rules,",
                "new count",
                "Two statements can become|one by joining them with “and.”",
            ),
            2 => (
                "Set theory",
                "ZFC",
                "Zermelo–Fraenkel set theory|with the axiom of choice.",
            ),
            3 => (
                "A set is a",
                "collection.",
                "The passengers on a flight|form a set.",
            ),
            4 => (
                "The pairing",
                "axiom",
                "Put two objects together|to form a set.",
            ),
            5..=7 => (
                "One recipe,",
                "many tests",
                "Start with a set.|Keep the members that|pass your test.",
            ),
            _ => (
                "No single",
                "total",
                "The usual first-order ZFC has|infinitely many axioms.",
            ),
        };
        self.heading(first, second, detail);
        if beat <= 1 {
            let combine = ease((self.phase - 1.18) * 1.8);
            self.rings((910., 340.), 225.);
            if beat == 0 {
                self.text((910., 413.), 220, "dic", GOLD, "?");
            } else {
                for (index, label) in ["Rule one", "Rule two"].into_iter().enumerate() {
                    let sign = if index == 0 { -1. } else { 1. };
                    self.text(
                        (910., 353. + sign * (110. - 32. * combine)),
                        45,
                        "dc",
                        WHITE,
                        label,
                    );
                }
                self.group(combine, 0., 0.);
                self.text((910., 348.), 39, "dic", GOLD, "and");
                self.end();
            }
        } else if beat <= 4 {
            self.rings((916., 342.), 220.);
            self.circle((916., 342.), 190., MINT, 3., "none");
            let pairs = beat == 4;
            for index in 0..if pairs { 2 } else { 7 } {
                let angle = index as f64 * TAU / if pairs { 2. } else { 7. } + self.time * 0.09;
                let pos = point((916., 342.), if pairs { 86. } else { 117. }, angle);
                let radius = if pairs { 47. } else { 23. };
                self.circle(
                    pos,
                    radius,
                    INK,
                    2.,
                    if index % 2 == 0 { GOLD } else { MINT },
                );
                if pairs {
                    self.text(
                        (pos.0, pos.1 + 13.),
                        42,
                        "dic",
                        INK,
                        if index == 0 { "a" } else { "b" },
                    );
                }
            }
            if !pairs {
                self.text(
                    (916., 354.),
                    40,
                    "dc",
                    WHITE,
                    if beat == 2 { "Sets" } else { "Flight 7" },
                );
            }
        } else if beat < 8 {
            let larger = self.phase > 6.48;
            let chosen = |number: usize| {
                if larger {
                    number > 3
                } else {
                    number.is_multiple_of(2)
                }
            };
            let progress = ease((self.phase - if larger { 6.48 } else { 5.56 }) * 3.4);
            self.text((891., 163.), 32, "bc", DIM, "Starting set");
            for number in 1..=6 {
                let east = 606. + number as f64 * 81.;
                self.circle((east, 235.), 32., DIM, 2., INK);
                self.text((east, 245.), 30, "bc", WHITE, &number.to_string());
                if chosen(number) {
                    let center = lerp(
                        (east, 235.),
                        (
                            780. + if larger {
                                (number - 4) as f64
                            } else {
                                (number / 2 - 1) as f64
                            } * 112.,
                            497.,
                        ),
                        progress,
                    );
                    self.circle(center, 35., INK, 2., MINT);
                    self.text(
                        (center.0, center.1 + 11.),
                        32,
                        "bc",
                        INK,
                        &number.to_string(),
                    );
                }
            }
            self.text(
                (891., 376.),
                40,
                "dic",
                GOLD,
                if larger {
                    "Bigger than 3"
                } else {
                    "Even numbers"
                },
            );
            self.text((891., 584.), 28, "bc", DIM, "A subset");
        } else {
            self.rings((910., 343.), 232.);
            let infinity = |amount: f64| {
                let angle = amount * TAU;
                (910. + 194. * angle.sin(), 330. + 89. * (2. * angle).sin())
            };
            self.curve(infinity, 1., MINT, 6., false);
            self.plane(infinity, self.phase - 8., 0.84, GOLD);
            self.text((910., 490.), 27, "bc", WHITE, "A finite list of recipes");
        }
    }
    pub(super) fn conflict(&mut self, beat: usize, mask: Option<u8>) {
        if let Some(active) = mask {
            let possible = timetable(active);
            let (outbound, inbound) = possible.unwrap_or((true, true));
            if possible.is_some() {
                self.heading(
                    "Rules can",
                    "coexist.",
                    if !outbound {
                        "A working schedule:|no direct flights either way."
                    } else {
                        "Here’s one schedule that|obeys the selected rules."
                    },
                );
            } else {
                self.heading(
                    "Rules in",
                    "conflict",
                    "The return is both required|and forbidden.",
                );
            }
            self.flight_map(outbound, inbound, active & 4 != 0, 1., false);
        } else if beat <= 4 {
            let (first, second, detail) = match beat {
                0 => (
                    "Different",
                    "worlds",
                    "Different assumptions can|give different answers.",
                ),
                1 => (
                    "Consistent",
                    "rules",
                    "You can’t prove a statement|and its opposite.",
                ),
                2 => (
                    "Back to our",
                    "airline",
                    "Both rules together require|a direct flight back.",
                ),
                3 => (
                    "Rule three",
                    "No return",
                    "Forbid the flight from|Boston to Aspen.",
                ),
                _ => (
                    "A real",
                    "contradiction",
                    "The same rules force|both yes and no.",
                ),
            };
            self.heading(first, second, detail);
            if beat == 0 {
                self.text((910., 306.), 83, "dc", INK, "180°");
                self.text((910., 358.), 26, "bc", TEAL, "ON A PLANE");
                self.text((910., 459.), 83, "dc", INK, "270°");
                self.text((910., 511.), 26, "bc", TEAL, "ON OUR GLOBE ROUTE");
            } else {
                self.flight_map(
                    true,
                    beat != 3 || self.phase < 3.52,
                    beat >= 3 && self.phase > 3.32,
                    if beat == 2 {
                        ease((self.phase - 2.) * 2.)
                    } else {
                        1.
                    },
                    false,
                );
            }
        } else {
            let (first, second, detail) = match beat {
                5 => (
                    "An early",
                    "set rule",
                    "Any property defines a set.|What could go wrong?",
                ),
                6 | 7 => (
                    "Russell’s",
                    "paradox",
                    "Collect all sets that do not|contain themselves.|Is this collection a member?",
                ),
                _ => (
                    "A safer",
                    "recipe",
                    "Filter an existing set.|Don’t assume every property|makes a set.",
                ),
            };
            self.heading(first, second, detail);
            let center = (910., 337.);
            self.rings(center, 224.);
            if beat <= 6 {
                self.circle(center, 164., MINT, 3., "none");
                for index in 0..5 {
                    self.circle(
                        point(center, 109., self.time * 0.22 + index as f64 * TAU / 5.),
                        24.,
                        GOLD,
                        2.,
                        "none",
                    );
                }
                self.text(
                    (910., 372.),
                    105,
                    "dic",
                    WHITE,
                    if beat == 5 { "S" } else { "?" },
                );
            } else if beat == 7 {
                for (index, label) in ["Yes implies no.", "No implies yes."]
                    .into_iter()
                    .enumerate()
                {
                    self.reveal(7. + index as f64 * 0.48);
                    self.text(
                        (910., 303. + index as f64 * 97.),
                        45,
                        "dc",
                        if index == 0 { CORAL } else { GOLD },
                        label,
                    );
                    self.end();
                }
            } else {
                self.circle(center, 175., WHITE, 2., "none");
                self.circle((850., 340.), 91., MINT, 3., "none");
                self.text((850., 349.), 28, "bc", MINT, "Subset");
                self.text((954., 232.), 26, "bc", WHITE, "Set");
            }
        }
    }
    pub(super) fn limits(&mut self, beat: usize) {
        let (first, second, detail) = match beat {
            0 => (
                "Is ZFC",
                "consistent?",
                "No known contradiction.|That’s not a proof of safety.",
            ),
            1 => ("Kurt Gödel", "1931", "The limits of formal proof."),
            2 => (
                "Suppose a",
                "system is…",
                "Consistent, with checkable|proofs and enough arithmetic.",
            ),
            3 => (
                "The inside",
                "limit",
                "It can’t prove its own|consistency in the usual way.",
            ),
            4 => (
                "Step",
                "outside.",
                "A stronger theory can help,|at the cost of more assumptions.",
            ),
            5 => (
                "Unanswered",
                "questions",
                "Some statements can’t be|proved or disproved within|the system.",
            ),
            6 => (
                "Neither",
                "or both?",
                "These are two very|different situations.",
            ),
            7 => ("Always", "180°?", "Only if the assumptions fit."),
            _ => ("What are we", "assuming?", "Every proof starts somewhere."),
        };
        self.heading(first, second, detail);
        if beat >= 7 {
            self.route(90., 3., true);
            return;
        }
        if beat == 6 {
            for (index, (title, label)) in [
                ("Incomplete", "Some question: neither answer"),
                ("Contradictory", "Some question: both answers"),
            ]
            .into_iter()
            .enumerate()
            {
                let top = 253. + index as f64 * 174.;
                self.reveal(6. + index as f64 * 0.48);
                self.text(
                    (635., top),
                    53,
                    "d",
                    if index == 0 { MINT } else { CORAL },
                    title,
                );
                self.text((637., top + 54.), 32, "", WHITE, label);
                self.end();
            }
            return;
        }
        let center = (909., 339.);
        self.rings(center, 238.);
        for index in 0..4 {
            let radius = 142. + index as f64 * 19.;
            let angle = self.time * 0.14 * (if index % 2 == 0 { 1. } else { -1. }) + index as f64;
            self.group(0.65, 0., 0.);
            self.curve(
                |value| point(center, radius, angle + value * PI * 1.65),
                1.,
                MINT,
                1.4,
                false,
            );
            self.end();
            self.circle(point(center, radius, angle), 4., GOLD, 1., GOLD);
        }
        let label = match beat {
            0 => "ZFC",
            1 => "1931",
            2 => "2 + 2 = 4",
            3 | 4 => "Theory",
            _ => "?",
        };
        self.text(
            (909., 358.),
            if beat == 5 { 92 } else { 48 },
            "dc",
            WHITE,
            label,
        );
        if beat == 4 {
            let amount = ease((self.phase - 4.) * 2.);
            self.circle(center, 203. + amount * 81., GOLD, 3., "none");
            self.star(point(center, 203. + amount * 81., -1.), 17., GOLD);
        }
    }
}
