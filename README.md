# Axioms · Two interactive films

## Axioms II · The Infinite Palace

Five identical square tiles must meet at one corner. Can you design a floor that fits them? This 17-minute film starts with the empty set and builds numbers, lengths and families of ever larger infinities before returning to that impossible floor. You can start here without seeing the first film.

Open **`out/palace/Axioms-II.html`** after building. Four optional experiments let you count lighting designs, defeat a proposed list of them, switch the rule about sets containing themselves and walk on three different tiled floors. **Transcript & sources** includes a guide to all ten headings, further proofs and reading. For linear playback use **`out/palace/Axioms-II.mp4`** with its 13 chapters and English subtitle track, or the separate **`out/palace/Axioms-II.srt`** captions.

At 0:54 the film explains ZFC: Zermelo and Fraenkel are two mathematicians; C stands for the axiom of Choice. Ten headings are one way to group these rules, not a count of the axioms of all mathematics. Separation and Replacement each stand for a whole family of rules.

## Axioms · Where math begins

Can a triangle have three right angles? Start at the North Pole with a plane ticket and find out. This six-minute narrated film uses a two-airport airline and two different kinds of geometry to explain how axioms work. No formal logic background is needed.

Open **`out/Axioms.html`** in a browser after building. You only need that one file: the pictures, fonts, sound, captions, transcript, and Rust/WebAssembly player are embedded. Playback does not need a server or an internet connection. External reading links require internet access.

The player pauses three times. Try two schedules under the same rule, slide the angle at the pole to change a spherical triangle, and switch off one of three conflicting rules to fix the airline. Choose **Experiments** to jump directly to any activity, or turn off **Pause for experiments** to watch continuously. Select a line in **Transcript & sources** to hear it again.

Use Space or K to play or pause, arrow keys to seek five seconds, C for English captions, M for sound, and F for fullscreen. On a focused control, the standard button or slider keys take precedence. Reduced motion uses a representative still for each line of narration.

For projection or a regular video player, use **`out/Axioms.mp4`** (1080p, 24 fps, chapters, and an English subtitle track). The MP4 tells the full story but has no interactive pauses. `out/Axioms.srt` is a separate caption file for players that need one. Generated media and tool downloads are intentionally not committed.

## Build from source

Use stable Rust with the `wasm32-unknown-unknown` target, the matching `wasm-bindgen-cli` version, and FFmpeg with libmp3lame, libx264, and AAC. Put FFmpeg at `.tools/ffmpeg.exe` or set `FFMPEG` to its executable path. The Windows CPU build of [sherpa-onnx v2.0.4](https://github.com/k2-fsa/sherpa-onnx/releases/tag/v2.0.4) is the default narrator. Extract `sherpa-onnx-v2.0.4-win-x64-shared-MD-Release.tar.bz2` to `.tools/` or set `TTS` to your platform’s `sherpa-onnx-offline-tts` executable.

Extract [Kokoro v1.0](https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/kokoro-multi-lang-v1_0.tar.bz2) under `.tools/`. The directory `.tools/kokoro-multi-lang-v1_0/` must contain `model.onnx`, `voices.bin`, `lexicon-us-en.txt`, and `tokens.txt`. The archive SHA-256 is `60703707bc05ccd48d60e1eb723f38b07d6e474795a0b6a588d7220400e0f7a4`.

### First film

Run from this checkout:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo run --release --locked --bin narrate
cargo run --release --locked --bin studio -- atlas
cargo build --locked --profile web --target wasm32-unknown-unknown --lib
wasm-bindgen --target no-modules --no-typescript --out-dir out --out-name atlas target/wasm32-unknown-unknown/web/axiom_atlas.wasm
cargo run --release --locked --bin studio -- package
cargo run --release --locked --bin studio -- movie
```

`film.txt` supplies both narration and captions. Each heading starts a chapter; each nonempty line is a timed cue. Keep cue order synchronized with the scene choreography in `src/art/`. The voice generator caches individual takes by line in `out/voice/`. Start with a fresh cache when changing pronunciation, synthesis settings, or the model. The mixer synthesizes an original score under the speech. Both editions use the same timeline and Rust drawing code.

### The Infinite Palace

Use the same tools, including Kokoro’s `lexicon-gb-en.txt`, plus a local Python environment with [Chatterbox](https://github.com/resemble-ai/chatterbox) (`chatterbox-tts` 0.1.7), PyTorch and SoundFile. Set `CHATTERBOX_PYTHON` to that environment’s Python executable or activate it first. The model loader runs offline, so cache the English [ResembleAI/chatterbox](https://huggingface.co/ResembleAI/chatterbox) weights before rendering. For example, with network access in the activated environment, run `python -c "from chatterbox.tts import ChatterboxTTS; ChatterboxTTS.from_pretrained(device='cpu')"` once.

The narrator first synthesizes a short British English guide with Kokoro’s `bm_george` (speaker 26 in this archive). Chatterbox generates the actual narration locally, with different expression settings for questions, exclamations and longer passages. No human voice sample is required. Rust handles timing, music, mixing and caption breaks, favouring nearby pauses. Changing the guide, model or global generation settings requires a fresh `out/palace/british/` take cache.

After installing the Rust target and CLI, use the feature on **every** Cargo command. These outputs are isolated from the first film.

```sh
cargo run --release --locked --features palace --bin narrate
cargo run --release --locked --features palace --bin studio -- atlas
cargo build --locked --profile web --target wasm32-unknown-unknown --features palace --lib
wasm-bindgen --target no-modules --no-typescript --out-dir out/palace --out-name atlas target/wasm32-unknown-unknown/web/axiom_atlas.wasm
cargo run --release --locked --features palace --bin studio -- package
cargo run --release --locked --features palace --bin studio -- movie
```

The sequel uses `palace.txt` for narration and the linked transcript, `palace-notes.html` for the mathematics and references, `src/art/palace/` for the constructions and `src/player/experiments.rs` for the extra controls. The circular floor maps come from reflecting a square in its own sides. The display preserves angles while making tiles near the edge appear smaller.

## Review

For the sequel, run `cargo run --release --features palace --bin studio -- contact`. Check the automatic stops after chapters 6, 7, 9 and 12. One lamp gives two designs; six give 64. Each diagonal switch changes the opposite lamp in the new row. Both diagrams are forbidden under Foundation and describe the same set under anti-foundation. Four, five and six corners should measure 90°, 72° and 60° respectively. Check the same controls on a narrow screen, then disable pauses and play through a chapter boundary.

Run `cargo run --release --bin studio -- contact` for one frame per cue and experiment, or `cargo run --release --bin studio -- still 196` for a single frame at 196 seconds. After a rebuild, play across the ends of chapters 2, 5 and 7 with automatic pauses on and off. At the pole angle of 90°, the total should be 270°. The three airline rules should conflict only when all three are selected. Check captions, transcript seeking, replay, and a narrow screen before distributing.

## Reading and credits

- Euclid’s [Book I](https://mathcs.clarku.edu/~djoyce/java/elements/bookI/bookI.html) and [Proposition 32](https://mathcs.clarku.edu/~djoyce/java/elements/bookI/propI32.html), David E. Joyce’s edition. The film paraphrases Euclid’s postulates and distinguishes them from his common notions.
- Stanford Encyclopedia of Philosophy: [Geometry in the 19th Century](https://plato.stanford.edu/entries/geometry-19th/), [Set Theory](https://plato.stanford.edu/entries/set-theory/), [Russell’s Paradox](https://plato.stanford.edu/entries/russell-paradox/), and [Gödel’s Incompleteness Theorems](https://plato.stanford.edu/entries/goedel-incompleteness/).
- The [Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M) `af_heart` voice supplies synthetic English narration for the first film. The sequel uses Chatterbox as described above. Audio generation is local.
- The [Natural Earth 1:110m land polygons](https://github.com/nvkelso/natural-earth-vector/blob/master/geojson/ne_110m_land.geojson) are public domain. The film models Earth as a sphere and uses an orthographic view; angle labels measure angles on the surface, not their projections on the screen. The airline and its rules are fictional.
- [DM Serif Display](https://github.com/google/fonts/tree/main/ofl/dmserifdisplay) and [Lato](https://github.com/google/fonts/tree/main/ofl/lato) are bundled under the SIL Open Font License. License notices are in `assets/` and in the interactive edition.
