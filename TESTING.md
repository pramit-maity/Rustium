# Rustium 0.5.0 · Verification

These are developer checks for the initial extraction from [Waypoint 0.5.0](https://github.com/pramit-maity/waypoint-browser/tree/790ef1096cffa7e306ed23af9202d04d077b530b) and the corresponding changes on Waypoint's main branch. The Waypoint installer released before this work was left unchanged.

| Check | Observed result |
| --- | --- |
| Rustium on Linux x86-64, Rust 1.100.1 | The library, reference shell, image worker and snapshot tool compiled. All seven tests passed twice, including a run with the default test stack. |
| Waypoint with the same Rustium module | All 73 shell tests passed on Linux. Some tests are shared with Rustium. |
| Separate Cargo project | [The minimal host](example.rs) built with the desktop feature disabled. It rendered the Field guide at 960 × 540 and found four links. |
| Interactive shell startup | Both windows opened on a virtual X11 display. [Screenshot of Rustium](preview.png) shows the reference window. |
| Graphics and navigation | The built-in checks exercised image rendering, scrolling, a link, tab history and text shaping. Both hosts followed a local HTTP 302 to the expected page with no reported asset failures. |
| Script worker | The optional Waypoint runtime started a test script and delivered two consecutive click events. The private storage round trip passed. |
| Windows x64 | Cross-compiled Rustium in release mode for `x86_64-pc-windows-gnu`. The Windows programs were not run on a Windows machine. |

## Reproduce the local checks

Build from the root with the pinned dependencies. Run these commands in order to put the image worker in the correct location.

```sh
cargo build --locked
cargo test --locked
cargo run --locked --bin rustium-shot -- --self-test
cargo run --locked --bin rustium-shot -- waypoint://start/guide guide.png
```

Use a new output filename each time. To check scripting, follow the [runtime instructions](EMBEDDING.md#optional-javascript). To exercise the shared integration in the [Waypoint checkout](https://github.com/pramit-maity/waypoint-browser), build and test its shell with `cargo build --locked --manifest-path components/browser-shell/Cargo.toml` and `cargo test --locked --manifest-path components/browser-shell/Cargo.toml`.

The build used local mirrors of the pinned Git sources and cached Cargo dependencies. These results cover selected behavior. They do not measure compatibility across the web, establish performance relative to another browser, certify process isolation or replace a security review.
