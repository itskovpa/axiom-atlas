use axiom_atlas::story::{Film, SCRIPT};
use hound::{WavReader, WavWriter};
use rayon::prelude::*;
use std::{env, f32::consts::TAU, fs, path::Path, process::Command};

const RATE: usize = 24000;
const MODEL: &str = ".tools/kokoro-multi-lang-v1_0";
const ENGINE: &str =
    ".tools/sherpa-onnx-v2.0.4-win-x64-shared-MD-Release/bin/sherpa-onnx-offline-tts.exe";

fn speech((index, text): (usize, &&str)) -> Vec<f32> {
    let path = format!("out/voice/{index:02}.wav");
    let script = text
        .replace("Gödel", "Goedel")
        .replace("That's", "That is")
        .replace(['“', '”'], "")
        .replace('-', " ");
    let key = format!("out/voice/{index:02}.txt");
    if !Path::new(&path).exists() || fs::read_to_string(&key).ok().as_ref() != Some(&script) {
        let run = Command::new(env::var("TTS").unwrap_or(ENGINE.into()))
            .args([
                format!("--kokoro-model={MODEL}/model.onnx"),
                format!("--kokoro-tokens={MODEL}/tokens.txt"),
                format!("--kokoro-voices={MODEL}/voices.bin"),
                format!("--kokoro-lexicon={MODEL}/lexicon-us-en.txt,assets/pronunciation.txt"),
                format!("--output-filename={path}"),
            ])
            .args([
                "--sid=3",
                "--speed=0.98",
                "--num-threads=3",
                "--tts-silence-scale=0.58",
                &script,
            ])
            .output()
            .expect("Set TTS to sherpa-onnx-offline-tts");
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        fs::write(key, &script).unwrap();
    }
    let mut wav = WavReader::open(&path).unwrap();
    assert_eq!(
        (wav.spec().sample_rate, wav.spec().channels),
        (RATE as u32, 1)
    );
    let mut data = wav
        .samples::<i16>()
        .map(|sample| sample.unwrap() as f32 / 32768.)
        .collect::<Vec<_>>();
    let active = |sample: &f32| sample.abs() > 0.007;
    let start = data
        .iter()
        .position(active)
        .expect("Empty narration")
        .saturating_sub(1800);
    let end = (data.iter().rposition(active).unwrap() + 3600).min(data.len());
    data.truncate(end);
    data.drain(..start);
    let rms = (data.iter().map(|sample| sample * sample).sum::<f32>() / data.len() as f32).sqrt();
    let gain = (0.128 / rms).min(4.0);
    data.iter_mut().for_each(|sample| *sample *= gain);
    println!("{index:02}  {:.2}s  {text}", seconds(data.len()));
    data
}

fn seconds(samples: usize) -> f64 {
    samples as f64 / RATE as f64
}

fn note(track: &mut [f32], at: f64, pitch: i32, level: f32, sustain: f32) {
    let frequency = 440.0 * 2.0_f32.powf((pitch - 69) as f32 / 12.0);
    for (sample, value) in track
        .iter_mut()
        .skip((at * RATE as f64) as usize)
        .take((RATE as f32 * sustain * 6.) as usize)
        .enumerate()
    {
        let time = sample as f32 / RATE as f32;
        let angle = frequency * time * TAU;
        let envelope = (1.0 - (-time * 32.0 / sustain).exp()) * (-time / sustain).exp();
        let tone = angle.sin()
            + 0.42 * (angle * 1.002).sin()
            + 0.21 * (angle * 2.001).sin()
            + 0.11 * (-time * 3.).exp() * (angle * 3.005).sin();
        *value += level * envelope * tone;
    }
}

fn score(film: &Film, track: &mut [f32]) {
    let chords = [
        [38, 45, 54, 61, 64, 69],
        [35, 42, 50, 57, 62, 66],
        [31, 38, 47, 54, 57, 62],
        [33, 40, 50, 56, 59, 64],
    ];
    let mut clock = 0.0;
    let mut bar = 0;
    while clock < film.duration - 5.0 {
        let chord = chords[bar % 4];
        let chapter = film.cues[film.index(clock)].chapter;
        for (index, pitch) in chord.into_iter().enumerate() {
            let base = index < 3;
            let shift = if chapter == 6 && index == 2 { -1 } else { 0 };
            if base || (bar + index) % 3 != 0 {
                note(
                    track,
                    clock + [0., 0.08, 0.16, 1.6, 2.4, 4.0][index],
                    pitch + shift,
                    if base { 0.009 } else { 0.006 },
                    if base { 2.8 } else { 1.25 },
                );
            }
        }
        clock += 6.4;
        bar += 1;
    }
    for cue in &film.cues {
        if cue.beat == 0 || (cue.chapter == 4 && (5..=9).contains(&cue.beat)) {
            let pitch = [74, 69, 71, 76, 78][cue.beat % 5];
            note(track, cue.start + 0.03, pitch, 0.024, 0.54);
            note(track, cue.start + 0.32, pitch + 12, 0.007, 0.6);
        }
    }
    for (index, pitch) in [50, 57, 64, 66, 74].into_iter().enumerate() {
        note(
            track,
            film.duration - 3.8 + index as f64 * 0.16,
            pitch,
            0.031,
            1.6,
        );
    }
}

fn main() {
    fs::create_dir_all("out/voice").unwrap();
    let lines = SCRIPT
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect::<Vec<_>>();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(3)
        .build()
        .unwrap();
    let clips: Vec<_> = pool.install(|| lines.par_iter().enumerate().map(speech).collect());
    let mut track = Vec::new();
    let mut times = String::new();
    let mut chapter = true;
    let mut clips = clips.into_iter();
    for line in SCRIPT.lines().filter(|line| !line.is_empty()) {
        if line.starts_with('#') {
            chapter = true;
            continue;
        }
        let start = seconds(track.len());
        let lead = if track.is_empty() {
            1.1
        } else if chapter {
            0.72
        } else {
            0.14
        };
        track.resize(track.len() + (lead * RATE as f64) as usize, 0.0);
        track.extend(clips.next().unwrap());
        times.push_str(&format!("{start:.5} {:.5}\n", seconds(track.len())));
        track.resize(
            track.len() + if line.ends_with('?') { 19500 } else { 11000 },
            0.0,
        );
        chapter = false;
    }
    track.resize(track.len() + RATE * 3, 0.0);
    times.push_str(&format!("{:.5}\n", seconds(track.len())));
    let film = Film::new(&times);
    score(&film, &mut track);
    let mut output = WavWriter::create(
        "out/mix.wav",
        hound::WavSpec {
            channels: 1,
            sample_rate: RATE as u32,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )
    .unwrap();
    let length = track.len();
    for (index, sample) in track.into_iter().enumerate() {
        let fade = ((length - index) as f32 / RATE as f32 / 1.9).min(1.0);
        output
            .write_sample((sample.tanh() * fade * 31500.) as i16)
            .unwrap();
    }
    output.finalize().unwrap();
    fs::write("out/times.txt", times).unwrap();
    let status = Command::new(env::var("FFMPEG").unwrap_or(".tools/ffmpeg.exe".into()))
        .args([
            "-v",
            "error",
            "-y",
            "-i",
            "out/mix.wav",
            "-b:a",
            "112k",
            "out/audio.mp3",
        ])
        .status()
        .unwrap();
    assert!(status.success());
    println!("{} cues, {:.2} seconds", film.cues.len(), film.duration);
}
