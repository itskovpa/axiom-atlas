use super::*;
use std::io::Write;
use std::process::Stdio;

const HOST: &str = r#"
import json, sys, torch, soundfile
from chatterbox.tts import ChatterboxTTS
model = ChatterboxTTS.from_pretrained(device='cuda' if torch.cuda.is_available() else 'cpu')
model.prepare_conditionals(sys.argv[1])
for path, seed, line, expression in json.load(sys.stdin):
    torch.manual_seed(seed)
    audio = model.generate(line, exaggeration=expression, cfg_weight=0.46, temperature=0.68)
    soundfile.write(path, audio.squeeze().numpy(), model.sr, subtype='PCM_16')
    print(path, audio.shape[-1]/model.sr, flush=True)
"#;

fn take(index: usize, text: &str) -> (String, u32, String, f64) {
    let seed = 4311 + index as u32;
    let spoken = text
        .replace(
            "Z for Zermelo. F for Fraenkel.",
            "Zed, for Zer-mellow. Eff, for Frankel.",
        )
        .replace("And C?", "And See?")
        .replace("Z. F. C.", "Zed. Eff. See!")
        .replace("ZFC.", "Zed, Eff, See.")
        .replace("Gödel", "Goedel")
        .replace("Georg Cantor", "George Cantor")
        .replace("Aczel", "Axel")
        .replace("bisimulation", "bye simulation")
        .replace(" A squared", " ay squared")
        .replace(" A must", " ay must")
        .replace('’', "'");
    let expression = if text.contains('?') {
        0.59
    } else if text.contains('!') {
        0.55
    } else if text.len() > 118 {
        0.37
    } else {
        0.43
    };
    (
        media(&format!("british/{index:03}.wav")),
        seed,
        spoken,
        expression,
    )
}

fn british_reference() -> String {
    let reference = media("ref26.wav");
    if !Path::new(&reference).exists() {
        let run = Command::new(env::var("TTS").unwrap_or(ENGINE.into()))
            .args([
                format!("--kokoro-model={MODEL}/model.onnx"),
                format!("--kokoro-tokens={MODEL}/tokens.txt"),
                format!("--kokoro-voices={MODEL}/voices.bin"),
                format!("--kokoro-lexicon={MODEL}/lexicon-gb-en.txt"),
                format!("--output-filename={reference}"),
            ])
            .args(["--sid=26", "--speed=0.95", "--num-threads=4", "--tts-silence-scale=0.55",
                "Picture a palace with a garden, a path through the glass doors, and a rather curious staircase. How far could we walk before we reached the last floor?"])
            .output().expect("Set TTS to sherpa-onnx-offline-tts");
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
    reference
}

pub fn generate(lines: &[&str]) -> Vec<Vec<f32>> {
    fs::create_dir_all(media("british")).unwrap();
    let reference = british_reference();
    let jobs = lines
        .iter()
        .enumerate()
        .map(|(index, text)| take(index, text))
        .collect::<Vec<_>>();
    let pending = jobs
        .iter()
        .filter(|job| {
            !Path::new(&job.0).exists()
                || fs::read_to_string(format!("{}.json", job.0)).ok()
                    != Some(serde_json::to_string(job).unwrap())
        })
        .collect::<Vec<_>>();
    if !pending.is_empty() {
        let mut engine =
            Command::new(env::var("CHATTERBOX_PYTHON").unwrap_or_else(|_| "python".into()))
                .env("HF_HUB_OFFLINE", "1")
                .env("PYTHONUTF8", "1")
                .env("TQDM_DISABLE", "1")
                .args(["-B", "-c", HOST, &reference])
                .stdin(Stdio::piped())
                .spawn()
                .expect("Set CHATTERBOX_PYTHON to the Chatterbox interpreter");
        engine
            .stdin
            .take()
            .unwrap()
            .write_all(&serde_json::to_vec(&pending).unwrap())
            .unwrap();
        assert!(engine.wait().unwrap().success(), "Chatterbox failed");
        for job in pending {
            fs::write(
                format!("{}.json", job.0),
                serde_json::to_string(job).unwrap(),
            )
            .unwrap();
        }
    }
    jobs.par_iter()
        .enumerate()
        .map(|(index, job)| read_take(index, lines[index], &job.0))
        .collect()
}
