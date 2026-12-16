# Leanview

Leanview is an experimental browser engine written in Rust. It does not embed a system WebView or Chromium.

## Current milestone

Leanview includes an optional native desktop shell (`leanview --desktop [URL]`) built with winit and softbuffer. It opens a native window, draws its own address bar and page text, performs network page loads on a worker thread, and sleeps between window events to avoid a continuous redraw loop. It does not use WebView2. Use Ctrl+L to focus the address field, Enter to navigate, and the mouse wheel or Page Up/Down to scroll.


The dependency-free prototype parses a small subset of HTML into a document tree and emits a readable text view. It handles common void elements, comments, raw text, common entities, a small CSS cascade (`tag`, `.class`, `#id`, inline rules), `display`/`visibility`, and an SVG block-flow painter with basic margins, padding, font sizing, and colors. This is an engine experiment, not yet a graphical browser. It does not run JavaScript, load media, or implement the browser APIs needed by YouTube or most modern sites.

Run with an HTML file path, an HTTP(S) URL, or pipe HTML on standard input:

```powershell
cargo run -- page.html
Get-Content page.html -Raw | cargo run
cargo run -- page.html --svg=page.svg --width=1024
cargo run -- https://example.com
```

## Roadmap

1. Separate tokenizer, DOM, and renderer into library modules with focused fixtures.
2. Add CSS parsing, computed styles, block/inline layout, and deterministic raster output.
3. Add networking and navigation after the document pipeline is testable.
4. Add a native desktop shell and benchmark idle CPU, load CPU, and memory on repeatable pages.
5. Add JavaScript only after origin boundaries and process isolation are designed.

Compatibility, security, and performance are not production-ready. Do not use this prototype for sensitive browsing.


HTTP(S) navigation fetches the HTML document and up to 16 linked stylesheets. Other subresources, A Rust JavaScript interpreter runs inline and up to eight fetched external classic scripts with a minimal `document.body.innerText`/`textContent`/`innerHTML` shim and loop/recursion limits. Per-request network timeouts and a 45-second resource-load budget cap page loading. The full DOM, events, cookies, forms, images, and media remain unimplemented; this is not a YouTube-capable browser.
