use super::{Lab, attr, input, pressed, show, text};
use crate::edition::light;

pub(super) const EXPERIMENTS: [&str; 4] = [
    "Count the lighting designs",
    "Try to catch the missing pattern",
    "Change the rule about loops",
    "Walk across an impossible floor",
];

pub(super) fn controls(chapter: usize) -> (&'static str, &'static str, &'static str) {
    match chapter {
        5 => (
            "Add a lamp. How many different designs can you make?",
            "<label for='lamps'>Lamps</label><input id='lamps' type='range' min='1' max='6' value='3'><output id='count' for='lamps'></output>",
            "lamps",
        ),
        6 => (
            "Flip any circled switch. Can you make the new row match a listed row?",
            "<button id='bit0' data-action='flip:0'>1</button><button id='bit1' data-action='flip:1'>2</button><button id='bit2' data-action='flip:2'>3</button><button id='bit3' data-action='flip:3'>4</button><button id='bit4' data-action='flip:4'>5</button><button id='bit5' data-action='flip:5'>6</button><button data-action='shuffle'>New list</button>",
            "bit0",
        ),
        8 => (
            "Each arrow means “contains”. What changes when the rules allow rooms inside themselves?",
            "<button id='ban' data-action='graph:0'>Foundation</button><button id='permit' data-action='graph:1'>Anti-foundation</button>",
            "ban",
        ),
        11 => (
            "Choose how many tiles meet at one corner. Then try moving across the curved floor.",
            "<button id='floor4' data-action='floor:4'>Four</button><button id='floor5' data-action='floor:5'>Five</button><button id='floor6' data-action='floor:6'>Six</button><label id='walk'>Walk <input type='range' aria-label='Walk across the floor' id='travel' min='-70' max='70' value='0'></label><button id='centre' data-action='centre'>Re-centre</button>",
            "floor5",
        ),
        _ => unreachable!(),
    }
}

pub(super) fn change(lab: Option<Lab>, action: &str, value: usize) -> Option<Lab> {
    match (lab?, action) {
        (Lab::Lamps(_), "lamps") => Some(Lab::Lamps(input("lamps").value_as_number() as usize)),
        (Lab::List(design), "flip") => Some(Lab::List(design ^ (1 << (5 + value)))),
        (Lab::List(design), "shuffle") => Some(Lab::List((design % 31) + 1)),
        (Lab::Graph(_), "graph") => Some(Lab::Graph(value)),
        (Lab::Floor(count, _), "travel") => {
            Some(Lab::Floor(count, input("travel").value_as_number() / 100.))
        }
        (Lab::Floor(count, _), "centre" | "floor") => {
            input("travel").set_value("0");
            Some(Lab::Floor(
                if action == "centre" { count } else { value },
                0.,
            ))
        }
        _ => lab,
    }
}

pub(super) fn explain(lab: Lab) {
    match lab {
        Lab::Lamps(count) => {
            text("count", &count.to_string());
            text(
                "answer",
                &format!(
                    "{} designs, including all dark. Each extra lamp doubles the count: one copy with it off, one with it on.",
                    1 << count
                ),
            );
        }
        Lab::List(design) => {
            let mut answer = Vec::new();
            for index in 0..6 {
                let id = format!("bit{index}");
                let lit = light(index, index, design);
                pressed(&id, lit);
                attr(
                    &id,
                    "aria-label",
                    &format!("Switch {} in row {}", index + 1, index + 1),
                );
                answer.push(if lit { "off" } else { "on" });
            }
            text(
                "answer",
                &format!(
                    "New row: {}. It always differs from row 1 at lamp 1, row 2 at lamp 2, and so on.",
                    answer.join(", ")
                ),
            );
        }
        Lab::Graph(which) => {
            pressed("ban", which == 0);
            pressed("permit", which == 1);
            text(
                "answer",
                if which == 0 {
                    "Both loops fail. In each picture, every room contains another room from the group or itself."
                } else {
                    "Both describe the same set. From either starting dot, there is always exactly one arrow to follow. Removing the ban alone would not guarantee this."
                },
            );
        }
        Lab::Floor(count, travel) => {
            for corner in 4..=6 {
                pressed(&format!("floor{corner}"), count == corner);
            }
            show("walk", count != 4);
            show("centre", count != 4);
            text(
                "answer",
                &format!(
                    "{count} equal angles of {}° fill one turn. {}",
                    360 / count,
                    if count == 4 {
                        "A flat floor has no space for a fifth right angle."
                    } else if travel == 0. {
                        "The white ring marks the shared corner. The map makes distant tiles look smaller."
                    } else {
                        "Follow the white ring. You moved, but the tiles did not change size. Only the view changed."
                    }
                ),
            );
        }
    }
}
