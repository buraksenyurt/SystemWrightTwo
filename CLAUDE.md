# System Wright II

Educational puzzle game for practicing system design. Requirements: `PROJECT_OVERVIEW.md` (Turkish). Public repository `buraksenyurt/SystemWrightTwo`, started fresh (no earlier history) on 2026-12-12.

## Language convention
- **English:** workflow/job/step names, workflow comments and log messages, ruleset/label/branch names, code identifiers, code comments and doc comments, `Cargo.toml` descriptions, commit messages, PR titles and bodies, config files.
- **Turkish:** every `README.md`, `PROJECT_OVERVIEW.md` and other project docs, `CONTRIBUTING.md`, issue/PR templates, issue titles and bodies, player-facing content (case text, block descriptions, explanations). Block *names* stay English.
- The game's name is **System Wright II**. Technical keys keep the `systemwright` slug (`localStorage` keys, Blockly theme and npm package names).

## Workflow
- What is done, what is open and the decisions taken: `docs/ROADMAP.md`. Work is tracked as GitHub issues with labels; there are no milestones.
- Code comments don't cite issue numbers; explain the reason in the comment instead.
- PRs are opened with the owner's `gh` account, so the owner cannot be a reviewer; add `--assignee buraksenyurt` instead.
- `main` is protected by the `main-protection` ruleset: PR required, squash merge only, required check `ci-ok`, no force push or deletion. Never push to `main` directly.
- The game is a desktop-only Tauri app that must run on Windows, macOS and Linux. No browser deployment; the UI still builds with Trunk and its e2e tests run in headless Chromium.
- Distribution: pushing a `v*` tag runs `.github/workflows/release.yml`, which attaches unsigned Windows/macOS (Apple Silicon)/Linux installers to a draft release that the owner publishes; anyone can download it. The tag must equal the version in `src-tauri/Cargo.toml` and the root `Cargo.toml`. License: MIT.
- CI builds the desktop app on Linux and Windows in `ci-ok` (`desktop` job, from the `dist` job's artifact). macOS (tests + desktop build) runs in `.github/workflows/macos.yml` on every PR and push to `main`, outside `ci-ok`, because hosted macOS runners have hung before.
- Keep code portable: no Windows-only APIs or paths. Issues labelled `parked` (pilot, new-player tests, desktop verification) stay untouched unless asked.
- Player progress is saved in the WebView's `localStorage`.
- New CI jobs go into the `needs` list of `ci-ok` in `.github/workflows/ci.yml`; don't edit the ruleset for that.

## Rust version
- Always the latest stable Rust, locally and in CI (`rust-toolchain.toml` → `stable`); no MSRV support. Newest stable language features (e.g. let chains) are fine.
- `rust-version` in `Cargo.toml` is the stable release last verified on; bump it when using a newer feature.

## Checks
```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p game-core --target wasm32-unknown-unknown
cargo clippy -p web --target wasm32-unknown-unknown -- -D warnings
```
Blockly adapter: `cd crates/web/blockly-adapter && npm ci && npm test` (Playwright, headless Chromium); `npm ci` is also needed before any `trunk` build.
End-to-end: `cd crates/web && trunk build --release`, then `cd e2e && npm ci && npm test` (replays the sample game log against `dist`).
Desktop: `cargo tauri dev` / `cargo tauri build` from the repo root (Tauri CLI 2). `src-tauri` is its own Cargo workspace and needs `crates/web/dist`, so it is not part of the workspace checks; CI checks it with `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --features tauri/custom-protocol -- -D warnings` and the matching `cargo build`.
Web UI: `cd crates/web && trunk serve` (Leptos 0.8 CSR, Trunk). Locally, wrap linking cargo/trunk commands in VS 2022 `vcvars64.bat` (see memory) on this Windows machine.
