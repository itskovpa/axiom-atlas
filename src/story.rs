#[cfg(not(feature = "palace"))]
pub const SCRIPT: &str = include_str!("../film.txt");
#[cfg(feature = "palace")]
pub const SCRIPT: &str = include_str!("../palace.txt");

pub fn media(file: &str) -> String {
    let directory = if cfg!(feature = "palace") {
        "out/palace"
    } else {
        "out"
    };
    format!("{directory}/{file}")
}

pub struct Cue {
    pub chapter: usize,
    pub beat: usize,
    pub start: f64,
    pub end: f64,
    pub text: &'static str,
    pub captions: Vec<Caption>,
}

pub struct Caption {
    pub start: f64,
    pub end: f64,
    pub text: &'static str,
}

#[cfg(feature = "palace")]
pub fn caption_break(text: &str) -> Option<usize> {
    if text.len() <= 78 {
        return None;
    }
    text.match_indices(' ')
        .map(|(at, _)| at)
        .filter(|&at| at.max(text.len() - at - 1) <= 84)
        .min_by_key(|&at| {
            let penalty = match text.as_bytes()[at - 1] {
                b'.' | b'?' | b'!' => 0,
                b',' | b';' | b':' => 12,
                _ => 22,
            };
            at.abs_diff(text.len() / 2) + penalty
        })
}

pub struct Film {
    pub titles: Vec<&'static str>,
    pub starts: Vec<usize>,
    pub cues: Vec<Cue>,
    pub duration: f64,
}

impl Film {
    pub fn new(times: &str) -> Self {
        let mut lines = times.lines();
        let mut film = Self {
            titles: vec![],
            starts: vec![],
            cues: vec![],
            duration: 0.0,
        };
        for text in SCRIPT.lines().filter(|line| !line.is_empty()) {
            if let Some(title) = text.strip_prefix("# ") {
                film.titles.push(title);
                film.starts.push(film.cues.len());
            } else {
                let chapter = film.titles.len() - 1;
                let mut timing = lines.next().unwrap().split_whitespace();
                let start = timing.next().unwrap().parse().unwrap();
                let end: f64 = timing.next().unwrap().parse().unwrap();
                let captions = match (timing.next(), timing.next()) {
                    (Some(at), Some(split)) => {
                        let at: usize = at.parse().unwrap();
                        let split = split.parse().unwrap();
                        vec![
                            Caption {
                                start,
                                end: split,
                                text: &text[..at],
                            },
                            Caption {
                                start: split,
                                end: end + 0.12,
                                text: &text[at + 1..],
                            },
                        ]
                    }
                    _ => vec![Caption {
                        start,
                        end: end + 0.12,
                        text,
                    }],
                };
                film.cues.push(Cue {
                    chapter,
                    beat: film.cues.len() - film.starts[chapter],
                    start,
                    end,
                    text,
                    captions,
                });
            }
        }
        film.duration = lines.next().unwrap().parse().unwrap();
        film
    }

    pub fn index(&self, time: f64) -> usize {
        self.cues
            .partition_point(|cue| cue.start <= time)
            .saturating_sub(1)
    }

    pub fn start(&self, chapter: usize) -> f64 {
        self.starts
            .get(chapter)
            .map_or(self.duration, |index| self.cues[*index].start)
    }
}
