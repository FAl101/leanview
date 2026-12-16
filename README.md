# Leanview

Leanview is an experimental browser engine written in Rust. It does not embed a system WebView or Chromium.

## Current milestone

The dependency-free prototype parses a small subset of HTML into a document tree and emits a readable text view. It handles common void elements, skips comments and non-rendered `head`/`script`/`style` content, and decodes a few common entities. This is an engine experiment, not yet a graphical browser.

Run with an HTML file path, or pipe HTML on standard input:

```powershell
cargo run -- page.html
Get-Content page.html -Raw | cargo run
```

## Roadmap

1. Separate tokenizer, DOM, and renderer into library modules with focused fixtures.
2. Add CSS parsing, computed styles, block/inline layout, and deterministic raster output.
3. Add networking and navigation after the document pipeline is testable.
4. Add a native desktop shell and benchmark idle CPU, load CPU, and memory on repeatable pages.
5. Add JavaScript only after origin boundaries and process isolation are designed.

Compatibility, security, and performance are not production-ready. Do not use this prototype for sensitive browsing.

