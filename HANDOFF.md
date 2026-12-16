# Leanview continuation handoff

Last updated: 2026-12-17

## Project

- Repository: https://github.com/FAl101/leanview (default branch: `main`)
- Local project folder: `F:\Leanview`
- Goal: an independent Rust desktop browser and rendering engine. Do not introduce WebView2, Chromium, Servo, or another embedded browser engine. The user wants low CPU use and eventual YouTube support, but the current prototype is far from that level.
- GitHub is the source of truth. `F:\Leanview` is a synced source folder without a `.git` directory; make project changes in GitHub or initialize a normal clone before using git there.

## Current state

- Native window/address bar implemented in `src/desktop.rs` using winit + softbuffer, with a small raster text renderer using fontdue/fontdb. It draws only extracted page text, not full styled web layouts.
- Loads HTML, up to 8 linked CSS files, and up to 8 classic JavaScript files; page loads run on a worker thread. Window redraws are event-driven and the event loop waits while idle.
- `src/lib.rs` has a hand-built HTML subset parser, basic CSS cascade and simple SVG flow painter, text renderer, script collection/body mutation helpers.
- `src/main.rs` has HTTP(S) loading through ureq, Boa JavaScript with a minimal `document.body` shim, script loop/recursion limits, CLI text/SVG output, and `--desktop` entrypoint.
- JavaScript, DOM, CSS, security, media, and site compatibility remain extremely limited. YouTube playback does not work. No repeatable CPU benchmark has been run; do not claim measured performance improvements.
- Successful latest CI: GitHub Actions run 49, ID `49880788934`, commit `ba0a8d133aa9cedfd0132831abf90f347d4ddd03` (handoff-only update after the same code passed in runs 46 and 47). It ran `cargo test --release` and `cargo build --release` successfully. Artifact: `leanview-windows-x86_64` (Windows executable ZIP), available from that Actions run for 90 days.
- The F: mirror has current `Cargo.toml`, source, README, and workflow. Its `Cargo.lock` is stale/minimal because local network/dependency fetching was unavailable; CI successfully resolves dependencies without `--locked`.

## Build and run

On a machine with Rust and network access:

```powershell
cd F:\Leanview
cargo run -- --desktop https://example.com
cargo run -- https://example.com
cargo run -- page.html --svg=page.svg --width=1024
cargo test --release
cargo build --release
```

The native shell can also be obtained from the artifact on the latest successful Actions run: https://github.com/FAl101/leanview/actions/runs/49880788934

## Recommended next work

1. Make a reproducible Cargo.lock commit through an internet-enabled build environment; CI currently resolves an empty/stale lockfile.
2. Add browser-oriented tests for the desktop navigation/message flow and basic DOM mutation; keep checks in GitHub Actions.
3. Improve the document-to-desktop pipeline from text-only output toward cached block/inline layout and raster paint. Keep redraws event-driven and measure idle CPU before making performance claims.
4. Build a real document API and event handling with explicit origin/security boundaries before attempting complex sites.
5. Treat YouTube as a later milestone requiring broad JavaScript/DOM support, fetch/event APIs, media source/HLS support, video codecs, audio/video synchronization, and compositing. Do not fake or overstate compatibility.

## New-chat prompt

“Continue the Leanview browser project. Read HANDOFF.md and README.md in https://github.com/FAl101/leanview, inspect the latest code and CI, then implement the next concrete milestone. Keep the engine independent and Rust-based with no WebView2. Work in the repo, verify with GitHub Actions, update HANDOFF.md, and continue until blocked by a real permission issue.”
