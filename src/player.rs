use crate::{
    edition::{Lab, STOPS, draw},
    story::Film,
};
use std::{cell::RefCell, fmt::Write, rc::Rc};
use wasm_bindgen::prelude::*;
use web_sys::{
    Document, Element, Event, HtmlAudioElement, HtmlElement, HtmlInputElement, HtmlSelectElement,
    KeyboardEvent,
};

#[cfg(not(feature = "palace"))]
use crate::art::timetable;
#[cfg(feature = "palace")]
mod experiments;
#[cfg(feature = "palace")]
use experiments::EXPERIMENTS;
#[cfg(not(feature = "palace"))]
const EXPERIMENTS: [&str; 3] = [
    "Try two flight schedules",
    "Change the triangle",
    "Fix the contradiction",
];

fn document() -> Document {
    web_sys::window().unwrap().document().unwrap()
}
fn el(id: &str) -> HtmlElement {
    document().get_element_by_id(id).unwrap().unchecked_into()
}
fn input(id: &str) -> HtmlInputElement {
    el(id).unchecked_into()
}
fn attr(id: &str, name: &str, value: &str) {
    el(id).set_attribute(name, value).unwrap();
}
fn text(id: &str, value: &str) {
    el(id).set_text_content(Some(value))
}
fn show(id: &str, visible: bool) {
    el(id).set_hidden(!visible)
}
fn pressed(id: &str, on: bool) {
    attr(id, "aria-pressed", if on { "true" } else { "false" })
}
fn clock(seconds: f64) -> String {
    let seconds = seconds as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

struct Player {
    film: Film,
    audio: HtmlAudioElement,
    panel: String,
    lab: Option<Lab>,
    captions: bool,
    caption: &'static str,
    position: f64,
    cue: usize,
    paused: bool,
    reduced: bool,
}

impl Player {
    fn new() -> Self {
        let film = Film::new(&el("times").text_content().unwrap());
        let mut transcript = String::new();
        let mut marks = String::new();
        for (index, cue) in film.cues.iter().enumerate() {
            if cue.beat == 0 {
                write!(transcript, "<h3>{}</h3>", film.titles[cue.chapter]).unwrap();
                if index > 0 {
                    write!(
                        marks,
                        "<i style='left:{:.3}%'></i>",
                        cue.start * 100. / film.duration
                    )
                    .unwrap();
                }
            }
            write!(
                transcript,
                "<button data-action='cue:{index}' id='cue{index}'><time>{}</time>{}</button>",
                clock(cue.start),
                cue.text
            )
            .unwrap();
        }
        el("transcript").set_inner_html(&transcript);
        el("marks").set_inner_html(&marks);
        input("seek").set_max(&film.duration.to_string());
        text("length", &clock(film.duration.round()));
        show("loading", false);
        show("full", document().fullscreen_enabled());
        let reduced = web_sys::window()
            .unwrap()
            .match_media("(prefers-reduced-motion: reduce)")
            .unwrap()
            .is_some_and(|media| media.matches());
        let captions = web_sys::window()
            .unwrap()
            .match_media("(max-width: 690px)")
            .unwrap()
            .is_some_and(|media| media.matches());
        pressed("cc", captions);
        Self {
            film,
            audio: el("audio").unchecked_into(),
            panel: String::new(),
            lab: None,
            captions,
            caption: "",
            position: 0.,
            cue: 0,
            paused: true,
            reduced,
        }
    }
    fn stop(&self, chapter: usize) -> f64 {
        self.film.cues[self.film.starts[chapter + 1] - 1].end + 0.12
    }
    fn toggle_panel(&mut self, kind: &str) {
        let old = self.panel.clone();
        self.panel = if old == kind {
            String::new()
        } else {
            kind.into()
        };
        let open = !self.panel.is_empty();
        show("panel", open);
        for name in ["chapters", "labs", "notes"] {
            attr(
                name,
                "aria-expanded",
                if name == self.panel { "true" } else { "false" },
            );
        }
        if !open {
            return;
        }
        let reading = kind == "notes";
        show("reading", reading);
        show("list", !reading);
        text(
            "paneltitle",
            match kind {
                "chapters" => "Chapters",
                "labs" => "Experiments",
                _ => "Transcript & sources",
            },
        );
        let mut list = String::new();
        if kind == "chapters" {
            for (chapter, title) in self.film.titles.iter().enumerate() {
                let current = self.film.cues[self.cue].chapter == chapter;
                write!(list,"<button data-action='chapter:{chapter}' id='ch{chapter}' aria-current='{current}'><span>{}</span>{title}</button>",clock(self.film.start(chapter))).unwrap();
            }
        } else if kind == "labs" {
            for (index, chapter) in STOPS.iter().enumerate() {
                write!(
                    list,
                    "<button data-action='lab:{chapter}'><span>{}</span>{}</button>",
                    clock(self.stop(*chapter)),
                    EXPERIMENTS[index]
                )
                .unwrap();
            }
        }
        el("list").set_inner_html(&list);
        el("panel").set_scroll_top(0);
        el("panel").scroll_into_view_with_bool(reading);
        if let Ok(Some(first)) = el("panel").query_selector("#list button, #reading a") {
            let _ = first.unchecked_into::<HtmlElement>().focus();
        }
    }
    fn start_lab(&mut self, chapter: usize) {
        self.toggle_panel("");
        self.audio.pause().unwrap();
        self.position = self.stop(chapter);
        self.audio.set_current_time(self.position);
        self.lab = Lab::for_chapter(chapter);
        #[cfg(feature = "palace")]
        let (prompt, controls, first) = experiments::controls(chapter);
        #[cfg(not(feature = "palace"))]
        let (prompt, controls) = match chapter {
            1 => (
                "Only Aspen to Boston is required. Can both schedules obey that rule?",
                "<button id='one' data-action='out'>Outbound only</button><button id='both' data-action='back'>Round trip</button>",
            ),
            4 => (
                "Change the angle at the pole. What happens to the total?",
                "<input type='range' id='angle' min='20' max='140' step='5' value='90' aria-label='Angle at the North Pole in degrees'><output id='degrees' for='angle'></output><button data-action='reset'>Reset</button>",
            ),
            _ => (
                "Can you switch off just one rule to make a possible schedule?",
                "<button id='rule1' data-action='rule:1'>1. Always return</button><button id='rule2' data-action='rule:2'>2. Fly east</button><button id='rule4' data-action='rule:4'>3. No return</button>",
            ),
        };
        text("prompt", prompt);
        el("options").set_inner_html(controls);
        show("lab", true);
        el("player").class_list().add_1("trying").unwrap();
        self.update_lab();
        self.update(true);
        #[cfg(not(feature = "palace"))]
        let first = match chapter {
            1 => "one",
            4 => "angle",
            _ => "rule1",
        };
        let _ = el(first).focus();
        el("stage").scroll_into_view_with_bool(true);
    }
    fn update_lab(&self) {
        #[cfg(feature = "palace")]
        if let Some(lab) = self.lab {
            experiments::explain(lab);
        }
        #[cfg(not(feature = "palace"))]
        match self.lab {
            Some(Lab::Flights(back)) => {
                pressed("one", !back);
                pressed("both", back);
                text(
                    "answer",
                    if back {
                        "This works too. Nothing forbids the return, so it’s possible."
                    } else {
                        "This works without a return flight. That means the return isn’t guaranteed."
                    },
                );
            }
            Some(Lab::Angle(angle)) => {
                text("degrees", &format!("{angle}°"));
                text(
                    "answer",
                    &format!(
                        "The two equator angles stay at 90°. The total is 180° + {angle}° = {}°.",
                        180 + angle
                    ),
                );
            }
            Some(Lab::Clash(mask)) => {
                for bit in [1, 2, 4] {
                    pressed(&format!("rule{bit}"), mask & bit != 0);
                }
                text(
                    "answer",
                    match timetable(mask) {
                        None => {
                            "Impossible. Rules 1 and 2 require the very flight that rule 3 forbids."
                        }
                        Some((false, false)) => {
                            "Consistent. With no flights, the return rule is never triggered."
                        }
                        Some((true, false)) => {
                            "Consistent. The eastbound flight can now fly without a return."
                        }
                        _ => "Consistent. A flight in each direction works with these rules.",
                    },
                );
            }
            None => return,
        }
        self.paint();
        attr("art", "aria-label", &el("answer").inner_text());
    }
    fn seek(&mut self, time: f64) {
        self.lab = None;
        show("lab", false);
        el("player").class_list().remove_1("trying").unwrap();
        self.position = time.clamp(0., self.film.duration);
        self.audio.set_current_time(self.position);
        self.update(true);
    }
    fn play(&self) {
        let _ = self.audio.play();
    }
    fn jump(&mut self, time: f64) {
        self.toggle_panel("");
        self.seek(time);
        self.play();
        el("stage").scroll_into_view_with_bool(true);
    }
    fn action(&mut self, action: &str) {
        let (name, value) = action.split_once(':').unwrap_or((action, "0"));
        let number = value.parse::<usize>().unwrap_or_default();
        let chapter = self.film.cues[self.cue].chapter;
        match name {
            "screen" if self.lab.is_some() => return,
            "screen" | "play" => {
                if self.lab.is_some() {
                    self.jump(self.film.start(chapter + 1));
                    let _ = el("play").focus();
                } else if self.audio.paused() {
                    if self.audio.ended() || self.position >= self.film.duration - 0.05 {
                        self.seek(0.)
                    }
                    self.play();
                } else {
                    self.audio.pause().unwrap();
                }
            }
            "mute" => {
                let mute = !self.audio.muted();
                self.audio.set_muted(mute);
                let title = if mute { "Unmute" } else { "Mute" };
                attr("mute", "title", title);
                attr("mute", "aria-label", title);
                attr(
                    "waves",
                    "d",
                    if mute {
                        "M16 9l6 6m-6 0 6-6"
                    } else {
                        "M16 8q4 4 0 8M19 4q8 8 0 16"
                    },
                );
            }
            "cc" => {
                self.captions = !self.captions;
                pressed("cc", self.captions);
            }
            "full" => {
                if document().fullscreen_element().is_some() {
                    document().exit_fullscreen()
                } else {
                    let _ = el("player").request_fullscreen();
                }
            }
            "prev" => self.jump(self.film.start(chapter.saturating_sub(1))),
            "next" => self.jump(self.film.start((chapter + 1) % self.film.starts.len())),
            "chapter" => self.jump(self.film.start(number)),
            "cue" => self.jump(self.film.cues[number].start),
            "chapters" | "notes" | "labs" => self.toggle_panel(name),
            "close" => {
                let old = self.panel.clone();
                self.toggle_panel("");
                if !old.is_empty() {
                    let _ = el(&old).focus();
                }
            }
            "lab" => self.start_lab(number),
            #[cfg(feature = "palace")]
            "floor" | "graph" | "flip" | "shuffle" | "centre" => {
                self.lab = experiments::change(self.lab, name, number);
                self.update_lab();
            }
            #[cfg(not(feature = "palace"))]
            "out" | "back" => {
                self.lab = Some(Lab::Flights(name == "back"));
                self.update_lab();
            }
            #[cfg(not(feature = "palace"))]
            "reset" => {
                input("angle").set_value("90");
                self.lab = Some(Lab::Angle(90));
                self.update_lab();
            }
            #[cfg(not(feature = "palace"))]
            "rule" => {
                if let Some(Lab::Clash(mask)) = self.lab {
                    self.lab = Some(Lab::Clash(mask ^ number as u8));
                    self.update_lab();
                }
            }
            _ => return,
        }
        self.update(true);
    }
    fn paint(&self) {
        let time = if self.reduced && self.position > 0. && self.lab.is_none() {
            let cue = &self.film.cues[self.film.index(self.position)];
            cue.start + (cue.end - cue.start) * 0.90
        } else {
            self.position.min(self.film.duration - 0.45)
        };
        let frame = draw(&self.film, time, self.lab);
        let art = el("art");
        if art.class_name() != frame.background {
            art.set_class_name(frame.background);
        }
        art.set_inner_html(&frame.svg);
    }
    fn update(&mut self, force: bool) {
        let paused = self.audio.paused();
        let time = self.audio.current_time().min(self.film.duration);
        if !force && self.paused == paused && (paused || self.position == time) {
            return;
        }
        if self.lab.is_none() && !paused && input("auto").checked() {
            for chapter in STOPS {
                let stop = self.stop(chapter);
                if self.position < stop && time >= stop {
                    self.start_lab(chapter);
                    return;
                }
            }
        }
        self.position = time;
        let index = self.film.index(time);
        let cue = &self.film.cues[index];
        let changed = index != self.cue;
        let caption = &cue.captions[cue
            .captions
            .partition_point(|part| part.start <= time)
            .saturating_sub(1)];
        if self.caption != caption.text {
            self.caption = caption.text;
            text("caption", self.caption);
        }
        let playing = !paused;
        let ended = self.audio.ended() || time >= self.film.duration - 0.05;
        if force || self.paused != paused || changed {
            let label = if playing {
                "Pause"
            } else if ended {
                "Replay"
            } else {
                "Play"
            };
            attr("play", "aria-label", label);
            attr("play", "title", &format!("{label} (Space)"));
            el("playicon").set_inner_html(if playing {
                "<path fill='currentColor' d='M5 4h4v16H5zM15 4h4v16h-4z'/>"
            } else {
                "<path fill='currentColor' d='M5 3 21 12 5 21Z'/>"
            });
            show("start", paused && time < 0.05 && self.lab.is_none());
            text("where", self.film.titles[cue.chapter]);
            attr(&format!("cue{}", self.cue), "aria-current", "false");
            attr(&format!("cue{index}"), "aria-current", "true");
            if self.panel == "chapters" {
                attr(
                    &format!("ch{}", self.film.cues[self.cue].chapter),
                    "aria-current",
                    "false",
                );
                attr(&format!("ch{}", cue.chapter), "aria-current", "true");
            }
            if self.lab.is_none() {
                attr("art", "aria-label", cue.text);
            }
            if self.lab.is_none() && (self.reduced || paused || force) {
                self.paint();
            }
        }
        if !self.reduced && !paused && !force {
            self.paint();
        }
        self.paused = paused;
        self.cue = index;
        show(
            "subtitles",
            self.captions && self.lab.is_none() && time > 0.05 && !ended,
        );
        let elapsed = clock(if ended {
            self.film.duration.round()
        } else {
            time
        });
        text(
            "time",
            &format!("{elapsed} / {}", clock(self.film.duration.round())),
        );
        let seek = input("seek");
        seek.set_value_as_number(time);
        seek.style()
            .set_property(
                "--played",
                &format!("{:.3}%", 100. * time / self.film.duration),
            )
            .unwrap();
        attr(
            "seek",
            "aria-valuetext",
            &format!("{elapsed}, {}", self.film.titles[cue.chapter]),
        );
    }
    fn event(&mut self, event: Event) {
        let Some(target) = event
            .target()
            .and_then(|item| item.dyn_into::<Element>().ok())
        else {
            return;
        };
        match event.type_().as_str() {
            "click" => {
                if let Ok(Some(element)) = target.closest("[data-action]") {
                    self.action(&element.get_attribute("data-action").unwrap());
                }
            }
            "input" => match target.id().as_str() {
                "seek" => self.seek(input("seek").value_as_number()),
                #[cfg(feature = "palace")]
                "lamps" | "travel" => {
                    self.lab = experiments::change(self.lab, &target.id(), 0);
                    self.update_lab();
                }
                #[cfg(not(feature = "palace"))]
                "angle" => {
                    self.lab = Some(Lab::Angle(input("angle").value_as_number() as u32));
                    self.update_lab();
                }
                "speed" => self.audio.set_playback_rate(
                    target
                        .unchecked_into::<HtmlSelectElement>()
                        .value()
                        .parse()
                        .unwrap(),
                ),
                _ => (),
            },
            "keydown" => {
                let key = event.unchecked_into::<KeyboardEvent>();
                if key.ctrl_key()
                    || key.meta_key()
                    || key.alt_key()
                    || matches!(target.tag_name().as_str(), "INPUT" | "SELECT")
                {
                    return;
                }
                match key.key().to_lowercase().as_str() {
                    " " if target.tag_name() != "BUTTON" => self.action("play"),
                    "k" => self.action("play"),
                    "f" => self.action("full"),
                    "c" => self.action("cc"),
                    "m" => self.action("mute"),
                    "arrowright" => self.seek(self.position + 5.),
                    "arrowleft" => self.seek(self.position - 5.),
                    "escape" if !self.panel.is_empty() => self.action("close"),
                    _ => return,
                }
                key.prevent_default();
            }
            _ => (),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    let player = Rc::new(RefCell::new(Player::new()));
    player.borrow_mut().update(true);
    for kind in ["click", "input", "keydown"] {
        let handle = player.clone();
        let listener =
            Closure::<dyn FnMut(Event)>::new(move |event| handle.borrow_mut().event(event));
        document()
            .add_event_listener_with_callback(kind, listener.as_ref().unchecked_ref())
            .unwrap();
        listener.forget();
    }
    let tick = Closure::<dyn FnMut()>::new(move || player.borrow_mut().update(false));
    web_sys::window()
        .unwrap()
        .set_interval_with_callback_and_timeout_and_arguments_0(tick.as_ref().unchecked_ref(), 33)
        .unwrap();
    tick.forget();
}
