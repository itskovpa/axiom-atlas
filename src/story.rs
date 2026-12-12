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
                let (start, end) = lines.next().unwrap().split_once(' ').unwrap();
                film.cues.push(Cue {
                    chapter,
                    beat: film.cues.len() - film.starts[chapter],
                    start: start.parse().unwrap(),
                    end: end.parse().unwrap(),
                    text,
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
