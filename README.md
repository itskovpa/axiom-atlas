# Axioms · Where math begins

Can a triangle have three right angles? Start at the North Pole with a plane ticket and find out. This six-minute narrated film uses a two-airport airline and two different kinds of geometry to explain how axioms work. No formal logic background is needed.

## Watch

Open **`out/Axioms.html`** in a browser after building. You only need that one file: the pictures, fonts, sound, captions, transcript, and Rust/WebAssembly player are embedded. Playback does not need a server or an internet connection. External reading links require internet access.

The player pauses three times. Try two schedules under the same rule, slide the angle at the pole to change a spherical triangle, and switch off one of three conflicting rules to fix the airline. Choose **Experiments** to jump directly to any activity, or turn off **Pause for experiments** to watch continuously. Select a line in **Transcript & sources** to hear it again.

Use Space or K to play or pause, arrow keys to seek five seconds, C for English captions, M for sound, and F for fullscreen. On a focused control, the standard button or slider keys take precedence. Reduced motion uses a representative still for each line of narration.

For projection or a regular video player, use **`out/Axioms.mp4`** (1080p, 24 fps, chapters, and an English subtitle track). The MP4 tells the full story but has no interactive pauses. `out/Axioms.srt` is a separate caption file for players that need one. Generated media and tool downloads are intentionally not committed.

## Build from source

Use stable Rust with the `wasm32-unknown-unknown` target, the matching `wasm-bindgen-cli` version, and FFmpeg with libmp3lame, libx264, and AAC. Put FFmpeg at `.tools/ffmpeg.exe` or set `FFMPEG` to its executable path. The Windows CPU build of [sherpa-onnx v2.0.4](https://github.com/k2-fsa/sherpa-onnx/releases/tag/v2.0.4) is the default narrator. Extract `sherpa-onnx-v2.0.4-win-x64-shared-MD-Release.tar.bz2` to `.tools/` or set `TTS` to your platform’s `sherpa-onnx-offline-tts` executable.

Extract [Kokoro v1.0](https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/kokoro-multi-lang-v1_0.tar.bz2) under `.tools/`. The directory `.tools/kokoro-multi-lang-v1_0/` must contain `model.onnx`, `voices.bin`, `lexicon-us-en.txt`, and `tokens.txt`. The archive SHA-256 is `60703707bc05ccd48d60e1eb723f38b07d6e474795a0b6a588d7220400e0f7a4`.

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

## Review

Run `cargo run --release --bin studio -- contact` for one frame per cue and experiment, or `cargo run --release --bin studio -- still 196` for a single frame at 196 seconds. After a rebuild, play across the ends of chapters 2, 5 and 7 with automatic pauses on and off. At the pole angle of 90°, the total should be 270°. The three airline rules should conflict only when all three are selected. Check captions, transcript seeking, replay, and a narrow screen before distributing.

## Reading and credits

- Euclid’s [Book I](https://mathcs.clarku.edu/~djoyce/java/elements/bookI/bookI.html) and [Proposition 32](https://mathcs.clarku.edu/~djoyce/java/elements/bookI/propI32.html), David E. Joyce’s edition. The film paraphrases Euclid’s postulates and distinguishes them from his common notions.
- Stanford Encyclopedia of Philosophy: [Geometry in the 19th Century](https://plato.stanford.edu/entries/geometry-19th/), [Set Theory](https://plato.stanford.edu/entries/set-theory/), [Russell’s Paradox](https://plato.stanford.edu/entries/russell-paradox/), and [Gödel’s Incompleteness Theorems](https://plato.stanford.edu/entries/goedel-incompleteness/).
- The [Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M) `af_heart` voice supplies synthetic English narration. Audio generation is local.
- The [Natural Earth 1:110m land polygons](https://github.com/nvkelso/natural-earth-vector/blob/master/geojson/ne_110m_land.geojson) are public domain. The film models Earth as a sphere and uses an orthographic view; angle labels measure angles on the surface, not their projections on the screen. The airline and its rules are fictional.
- [DM Serif Display](https://github.com/google/fonts/tree/main/ofl/dmserifdisplay) and [Lato](https://github.com/google/fonts/tree/main/ofl/lato) are bundled under the SIL Open Font License. License notices are in `assets/` and in the interactive edition.
