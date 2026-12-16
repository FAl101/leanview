# Leanview

Leanview is an experimental browser engine and native desktop shell written in Rust. It does not embed WebView2, Chromium, or another system web view.

## Current milestone

Run `cargo run -- --desktop [URL]` to open the native window. The shell draws an address bar and page text through winit and softbuffer, loads pages on a worker thread, and waits for input or window events between redraws. Click the address field or use Ctrl+L to focus it, press Enter to navigate, use the back/forward buttons or Alt+Left/Right for history, and the mouse wheel or Page Up/Down to scroll.

The engine can fetch an HTML page and a limited number of linked stylesheets and classic scripts. It parses a practical HTML subset, applies basic tag/class/id and inline CSS rules, paints simple SVG box-flow output, and runs JavaScript with Boa using a small `document.body` shim and execution limits. The CLI can also render text or SVG:

```powershell
cargo run -- page.html
Get-Content page.html -Raw | cargo run
cargo run -- https://example.com
cargo run -- page.html --svg=page.svg --width=1024
cargo run -- --desktop https://example.com
```

This is not yet a general-purpose browser. The desktop view currently displays extracted page text; standards-compliant DOM and layout, interaction events, forms, cookies, images, video/audio decoding, GPU compositing, and site compatibility are not implemented. YouTube playback is not supported. The project has no repeatable CPU or memory benchmark yet, so performance claims still need measurement.

## Next engineering milestones

1. Build a real DOM API and event loop with clear origin and execution boundaries.
2. Replace text-only desktop display with block and inline layout plus raster output.
3. Add images, fonts, and subresource loading with bounded memory and concurrency.
4. Profile idle, scrolling, and page-load CPU and memory on repeatable test pages.
5. Add media pipelines only after the document, JavaScript, and security foundations are in place.

Compatibility, security, and performance are not production-ready. Do not use this prototype for sensitive browsing.
