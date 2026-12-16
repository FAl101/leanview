# Leanview

A small Rust Windows desktop browser shell using the system Shell.Explorer control.

## Build

GitHub Actions builds the Windows executable on pushes to main. Start a build manually from Actions → Windows build → Run workflow. Download the `leanview-windows-x86_64` artifact from the completed run.

## Run locally

`cargo run -- https://example.com`

This prototype uses the legacy Internet Explorer engine, so many modern sites may not render correctly. It is not a production browser.
