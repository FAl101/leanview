# Leanview continuation handoff

Last updated: 2026-12-17

## Project

- Repository: https://github.com/FAl101/leanview (default branch: `main`)
- Local project folder: `F:\Leanview`
- Goal: an independent Rust desktop browser and rendering engine. Do not introduce WebView2, Chromium, Servo, or another embedded browser engine. The user wants low CPU use and eventual YouTube support, but the current prototype is far from that level.
- GitHub is the source of truth. `F:\Leanview` is a synced source folder without a `.git` directory and is now behind GitHub's latest desktop navigation changes. Make changes from GitHub or a normal clone. The environment's RTK.md requires shell commands to start with `rtk`, but the executable is missing, so local shell verification/sync is currently blocked; CI is the available build check.

## Current state

- Native window/address bar implemented in `src/desktop.rs` using winit + softbuffer, with a small raster text renderer using fontdue/fontdb. It draws only extracted page text, not full styled web layouts. The shell supports address click/Ctrl+L selection, back/forward buttons, Alt+Left/Right history, and normalized navigation; page loads run on a worker thread and stale results are ignored.
- Loads HTML, up to 8 linked CSS files, and up to 8 classic JavaScript files; page loads run on a worker thread. Window redraws are event-driven and the event loop waits while idle.
- `src/lib.rs` has a hand-built HTML subset parser, basic CSS cascade and simple SVG flow painter, text renderer, script collection/body mutation helpers.
- `src/main.rs` has HTTP(S) loading through ureq, URL-standard resource resolution through the `url` crate, Boa JavaScript with a minimal `document.body` shim, script loop/recursion limits, CLI text/SVG output, and `--desktop` entrypoint.
- JavaScript, DOM, CSS, security, media, and site compatibility remain extremely limited. YouTube playback does not work. No repeatable CPU benchmark has been run; do not claim measured performance improvements.
- Successful latest code CI: GitHub Actions run 57, ID `49882920033`, commit `3307d3d34fd14843102c2ace74d0b874aa157b9c`. It ran `cargo test --release` and `cargo build --release` successfully. Artifact: `leanview-windows-x86_64` (Windows executable ZIP), available from that Actions run for 90 days.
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

The native shell can also be obtained from the artifact on the latest successful Actions run: https://github.com/FAl101/leanview/actions/runs/49882920033

## Recommended next work

1. Make a reproducible Cargo.lock commit through an internet-enabled build environment; CI currently resolves an empty/stale lockfile.
2. Add browser-oriented tests for the desktop navigation/message flow and basic DOM mutation; keep checks in GitHub Actions.
3. Improve the document-to-desktop pipeline from text-only output toward cached block/inline layout and raster paint. Keep redraws event-driven and measure idle CPU before making performance claims.
4. Build a real document API and event handling with explicit origin/security boundaries before attempting complex sites.
5. Treat YouTube as a later milestone requiring broad JavaScript/DOM support, fetch/event APIs, media source/HLS support, video codecs, audio/video synchronization, and compositing. Do not fake or overstate compatibility.

## New-chat prompt

“Continue the Leanview browser project. Read HANDOFF.md and README.md in https://github.com/FAl101/leanview, inspect the latest code and CI, then implement the next concrete milestone. Keep the engine independent and Rust-based with no WebView2. Work in the repo, verify with GitHub Actions, update HANDOFF.md, and continue until blocked by a real permission issue.”
