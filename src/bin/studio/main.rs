#[cfg_attr(feature = "palace", path = "hall.rs")]
mod atlas;
use axiom_atlas::{
    edition::{Lab, STOPS, draw},
    story::{Film, media},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use image::{
    RgbaImage,
    imageops::{self, FilterType},
};
use rayon::prelude::*;
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::{Options, Tree},
};
use std::{
    collections::HashMap,
    env, fs,
    io::Write,
    process::{Command, Stdio},
    time::Instant,
};

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;
const FPS: usize = 24;
const NAME: &str = if cfg!(feature = "palace") {
    "The Infinite Palace"
} else {
    "Where Math Begins"
};
fn export(ext: &str) -> String {
    let stem = if cfg!(feature = "palace") {
        "Axioms-II"
    } else {
        "Axioms"
    };
    media(&format!("{stem}.{ext}"))
}
const FONTS: [&str; 4] = [
    "DMSerifDisplay-Regular",
    "DMSerifDisplay-Italic",
    "Lato-Regular",
    "Lato-Bold",
];

struct Studio {
    film: Film,
    options: Options<'static>,
    backgrounds: HashMap<&'static str, Vec<u8>>,
}
impl Studio {
    fn new() -> Self {
        let film = Film::new(&fs::read_to_string(media("times.txt")).unwrap());
        let mut options = Options::default();
        for font in FONTS {
            options
                .fontdb_mut()
                .load_font_data(fs::read(format!("assets/{font}.ttf")).unwrap());
        }
        let backgrounds = ["earth", "paper", "sky"]
            .into_iter()
            .map(|name| {
                (
                    name,
                    image::open(media(&format!("{name}.jpg")))
                        .unwrap()
                        .into_rgba8()
                        .into_raw(),
                )
            })
            .collect();
        Self {
            film,
            options,
            backgrounds,
        }
    }
    fn render(&self, time: f64, lab: Option<Lab>) -> Vec<u8> {
        let frame = draw(&self.film, time, lab);
        let tree = Tree::from_str(&frame.svg, &self.options).unwrap();
        let mut bitmap = Pixmap::from_vec(
            self.backgrounds[frame.background].clone(),
            resvg::tiny_skia::IntSize::from_wh(WIDTH, HEIGHT).unwrap(),
        )
        .unwrap();
        resvg::render(&tree, Transform::from_scale(1.5, 1.5), &mut bitmap.as_mut());
        bitmap.take()
    }
    fn contact(&self) {
        let mut sheet = RgbaImage::new(
            4 * 448,
            ((self.film.cues.len() + STOPS.len()) as u32).div_ceil(4) * 252,
        );
        for (index, cue) in self.film.cues.iter().enumerate() {
            let time = cue.start + (cue.end - cue.start) * 0.82;
            self.thumb(&mut sheet, index, time, None);
        }
        for (index, chapter) in STOPS.into_iter().enumerate() {
            self.thumb(
                &mut sheet,
                self.film.cues.len() + index,
                self.film.start(chapter + 1) - 0.25,
                Lab::for_chapter(chapter),
            );
        }
        sheet.save(media("frames.png")).unwrap();
    }
    fn thumb(&self, sheet: &mut RgbaImage, index: usize, time: f64, lab: Option<Lab>) {
        let image = RgbaImage::from_raw(WIDTH, HEIGHT, self.render(time, lab)).unwrap();
        let thumb = imageops::resize(&image, 448, 252, FilterType::Triangle);
        imageops::replace(
            sheet,
            &thumb,
            (index % 4 * 448) as i64,
            (index / 4 * 252) as i64,
        );
    }
    fn caption_files(&self) {
        let mut srt = String::new();
        let mut markers = format!(";FFMETADATA1\ntitle=Axioms: {NAME}\n");
        for cue in &self.film.cues {
            if cue.beat == 0 {
                markers += &format!(
                    "[CHAPTER]\nTIMEBASE=1/1000\nSTART={:.0}\nEND={:.0}\ntitle={}\n",
                    1000. * cue.start,
                    1000. * self.film.start(cue.chapter + 1),
                    self.film.titles[cue.chapter]
                );
            }
        }
        for (index, caption) in self
            .film
            .cues
            .iter()
            .flat_map(|cue| &cue.captions)
            .enumerate()
        {
            let mut text = caption.text.to_string();
            if text.len() > 49 {
                let middle = text
                    .match_indices(' ')
                    .min_by_key(|(pos, _)| pos.abs_diff(text.len() / 2))
                    .unwrap()
                    .0;
                text.replace_range(middle..middle + 1, "\n");
            }
            srt += &format!(
                "{}\n{} --> {}\n{text}\n\n",
                index + 1,
                stamp(caption.start),
                stamp(caption.end)
            );
        }
        fs::write(export("srt"), srt).unwrap();
        fs::write(media("chapters.txt"), markers).unwrap();
    }
    fn movie(&self) {
        self.caption_files();
        let mut encoder = Command::new(env::var("FFMPEG").unwrap_or(".tools/ffmpeg.exe".into()))
            .args([
                "-loglevel",
                "error",
                "-y",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "-s",
                "1920x1080",
                "-r",
                &FPS.to_string(),
                "-i",
                "pipe:0",
                "-i",
                &media("mix.wav"),
                "-i",
                &export("srt"),
                "-i",
                &media("chapters.txt"),
                "-map",
                "0:v",
                "-map",
                "1:a",
                "-map",
                "2:s",
                "-map_metadata",
                "3",
                "-map_chapters",
                "3",
                "-c:v",
                "libx264",
                "-threads:v",
                "12",
                "-crf",
                "18",
                "-preset",
                "veryfast",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-b:a",
                "112k",
                "-c:s",
                "mov_text",
                "-metadata:s:s:0",
                "language=eng",
                "-movflags",
                "+faststart",
                &export("mp4"),
            ])
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = encoder.stdin.take().unwrap();
        let count = (self.film.duration * FPS as f64).ceil() as usize;
        let start = Instant::now();
        for batch in (0..count).step_by(24) {
            let frames: Vec<_> = (batch..count.min(batch + 24))
                .into_par_iter()
                .map(|index| self.render(index as f64 / FPS as f64, None))
                .collect();
            for frame in frames {
                input.write_all(&frame).unwrap();
            }
            if batch % 480 == 0 {
                println!("{batch}/{count} in {:.1}s", start.elapsed().as_secs_f32());
            }
        }
        drop(input);
        assert!(encoder.wait().unwrap().success());
    }
    fn package(&self) {
        let (title, notes) = if cfg!(feature = "palace") {
            ("Axioms II · The Infinite Palace", "palace-notes.html")
        } else {
            ("Axioms · Where math begins", "sources.html")
        };
        let mut html = fs::read_to_string("player.html")
            .unwrap()
            .replace("@TITLE@", title)
            .replace("@SOURCES@", &fs::read_to_string(notes).unwrap());
        for font in FONTS {
            html = html.replace(&format!("@{font}@"), &encode(&format!("assets/{font}.ttf")));
        }
        for file in [
            "sky.jpg",
            "paper.jpg",
            "earth.jpg",
            "audio.mp3",
            "atlas_bg.wasm",
        ] {
            html = html.replace(&format!("@{file}@"), &encode(&media(file)));
        }
        html = html
            .replace(
                "@LICENSES@",
                &format!(
                    "{}\n\n{}",
                    include_str!("../../../assets/lato-OFL.txt"),
                    include_str!("../../../assets/dmserifdisplay-OFL.txt")
                )
                .replace('&', "&amp;")
                .replace('<', "&lt;"),
            )
            .replace("@TIMES@", &fs::read_to_string(media("times.txt")).unwrap())
            .replace(
                "@BINDINGS@",
                &fs::read_to_string(media("atlas.js")).unwrap(),
            );
        fs::write(export("html"), html).unwrap();
    }
}
fn encode(file: &str) -> String {
    STANDARD.encode(fs::read(file).unwrap())
}
fn stamp(seconds: f64) -> String {
    let ms = (seconds * 1000.).round() as u32;
    format!(
        "00:{:02}:{:02},{:03}",
        ms / 60000,
        ms / 1000 % 60,
        ms % 1000
    )
}
fn main() {
    let command = env::args().nth(1).unwrap_or_default();
    if command == "atlas" {
        atlas::make();
        return;
    }
    let studio = Studio::new();
    match command.as_str() {
        "movie" => studio.movie(),
        "contact" => studio.contact(),
        "package" => studio.package(),
        "still" => {
            let time = env::args()
                .nth(2)
                .unwrap_or_default()
                .parse()
                .unwrap_or(0.0);
            RgbaImage::from_raw(WIDTH, HEIGHT, studio.render(time, None))
                .unwrap()
                .save(media("poster.png"))
                .unwrap()
        }
        _ => panic!("Use atlas, still, contact, movie, or package"),
    }
}
