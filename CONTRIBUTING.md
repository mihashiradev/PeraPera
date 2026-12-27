# Contributing

Thanks for helping. Report bugs and ideas in [Issues](https://github.com/mihashiradev/PeraPera/issues) and send fixes as pull requests. Please discuss large changes in an issue first.

## Run it

You need Node.js 22+, Rust and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```
npm install
npm run tauri dev
```

No window appears: look for the green speech bubble in the tray. `npm run dev` opens just the settings UI in a browser, without Rust.

## How it works

```
keyboard ──► gesture ──► dictation ──► platform (typing)
                           ▲    │
                  audio ───┘    └────► overlay
```

| File in `src-tauri/src` | Purpose |
|---|---|
| `gesture.rs` | Turns key presses into start, stop and cancel. Pure logic |
| `transcript.rs` | Decides what the text field should contain and how to correct it. Pure logic |
| `dictation.rs` | The dictation thread: audio, model, language choice |
| `audio.rs` | Microphone input and resampling to 16 kHz |
| `models.rs` | Model list, downloads with SHA-256 checks |
| `overlay/` | The overlay, drawn without a WebView to save memory |
| `platform/` | Keyboard hook and typing for Windows and macOS |
| `src/` (repository root) | Settings window, Svelte |

## Check your changes

```
npm run check
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

GitHub Actions runs the same checks on Windows and macOS.

**Dictation without a microphone.** A debug build can read a WAV file (16-bit, mono). In this mode it does not listen to the keyboard or type into windows. It prints every edit instead: how many characters were erased and what was added.

```
npx tauri build --debug --no-bundle
PERAPERA_WAV=speech.wav src-tauri/target/debug/perapera > typed.log
node scripts/replay.mjs typed.log
```

## Guidelines

- Changes to `gesture.rs` and `transcript.rs` need a test: a bug there erases someone's text.
- UI texts live in `src/lib/i18n.svelte.ts` and `src-tauri/src/i18n.rs`. Add every new text in all three languages.
- Watch memory use. A small footprint is the point of this app.
- The `tinyasr` revision in `Cargo.toml`, `SOURCE` in `models.rs` and `scripts/models.mjs` must point to the same commit.
- Write commit messages in English as [Conventional Commits](https://www.conventionalcommits.org): `feat:`, `fix:`, `docs:`, `ci:`.

## Release

1. Bump the version in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `package.json`. Update `CHANGELOG.md` and `docs/release-notes.md`.
2. Push a `vX.Y.Z` tag. GitHub builds the installers into a draft release.
3. Test the files on Windows and macOS, then publish the draft.

## License

By contributing you agree to license your work under [GPL-3.0-or-later](LICENSE).
