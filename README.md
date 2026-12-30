# Rustium

**A Rust browser engine for building your own desktop browser.**  
0.5.0 · Developer preview · Maintained by [Pramit Maity](https://github.com/pramit-maity)

[Build the preview](#build-the-preview) · [Embed Rustium](EMBEDDING.md) · [Waypoint Browser](https://github.com/pramit-maity/waypoint-browser) · [Contribute](CONTRIBUTING.md) · [Request permission](https://github.com/pramit-maity/Rustium/issues/new?title=Permission%20request&body=Project%20name%3A%0AIntended%20use%3A%0AAudience%20and%20distribution%3A%0AFree%20or%20paid%3A%0A%0APlease%20omit%20confidential%20information.)

![Rustium Preview with a tab strip, address bar and a mountain scene on the local start page](preview.png)

*The Rustium reference browser running on Linux. The illustrated start page works offline.*

Rustium grew out of [Waypoint Browser](https://github.com/pramit-maity/waypoint-browser). We wanted to change the interface, tab model or profile policy without rewriting the code that turns an address into a page. Rustium exposes that code through a Rust library. Waypoint uses the [same engine module](https://github.com/pramit-maity/waypoint-browser/blob/main/components/browser-shell/src/rustium.rs) on its main branch.

The project takes inspiration from Chromium's role as a foundation for other browsers. Rustium has its own architecture and API. Compatibility with Chromium extensions, embedding APIs or the full web platform is outside this preview.

> **Source available under permission terms.** Inspection, local evaluation, testing and contributions are free. To use original Rustium code in another product or service, including a free browser, [request written permission from Pramit Maity](https://github.com/pramit-maity/Rustium/issues/new?title=Permission%20request) first. See the [license](LICENSE) and [file-specific terms](NOTICE.md).

## Choose a starting point

| You want to… | Start here |
| --- | --- |
| Change the browser's name, colour, start page or profile | Edit [brand.rs](brand.rs) and run the [reference browser](reference.rs). |
| Build your own UI | Use the [starter manifest](Starter.toml), [sample host](example.rs) and [embedding guide](EMBEDDING.md). |
| Turn a page into a PNG | Run [rustium-shot](snapshot.rs) with a URL and a new output filename. |
| Trace an address from request to pixels | Follow [navigation](nav.rs), [loading](net.rs), [page rendering](page.rs) and [frame delivery](rustium.rs). |

## Build the preview

Use Rust 1.100 or later, Cargo, Git and a native build toolchain. On Windows x64 use Developer PowerShell with Visual Studio C++ Build Tools, the Windows SDK, CMake and NASM. Linux desktop builds need X11, OpenGL, Fontconfig and the usual compiler and development packages. The first build downloads crates and pinned component sources.

```sh
git clone https://github.com/pramit-maity/Rustium.git
cd Rustium
cargo build --locked
cargo run --locked --bin rustium
```

Press **Ctrl+L** to enter an address, **Ctrl+T** to open a tab and **Alt+Left** to go back. Use `cargo run --locked --bin rustium -- --private` for an in-memory profile.

```sh
cargo test --locked
cargo run --locked --bin rustium-shot -- --self-test
cargo run --locked --bin rustium-shot -- waypoint://start/ start.png
```

The full build places the image worker beside the browser. Keep them together. JavaScript starts disabled in a fresh Rustium profile. [Build the optional runtime](EMBEDDING.md#optional-javascript) to test scripted pages.

## Inside the engine

```rust
let engine = rustium::Engine::default();
let mut view = engine.view([1280, 720])?;
view.navigate("waypoint://start/")?;
view.settle(std::time::Duration::from_secs(30))?;
let frame = view.frame()?;
```

This is the blocking path used for snapshots. Interactive hosts can poll for events, resize the viewport, scroll and route clicks. Each view owns its own history. The host decides how to display the resulting pixels and where to open a link.

| Stage | Component projects |
| --- | --- |
| Request and parse | [Loader](https://github.com/pramit-maity/waypoint-loader) · [HTML and DOM](https://github.com/pramit-maity/waypoint-dom) · [CSS](https://github.com/pramit-maity/waypoint-css) |
| Shape and position | [Text](https://github.com/pramit-maity/waypoint-text) · [Images](https://github.com/pramit-maity/waypoint-image) · [Layout](https://github.com/pramit-maity/waypoint-layout) |
| Produce pixels | [Paint](https://github.com/pramit-maity/waypoint-paint) · [Compositor](https://github.com/pramit-maity/waypoint-compositor) |
| Run scripts when enabled | [JavaScript](https://github.com/pramit-maity/waypoint-js) · [Web runtime](https://github.com/pramit-maity/waypoint-runtime) |
| Host the page | [Desktop shell](https://github.com/pramit-maity/waypoint-shell) · [Storage](https://github.com/pramit-maity/waypoint-storage) |

Nine component repositories are pinned in [Cargo.toml](Cargo.toml). The desktop shell was adapted into this repository. JavaScript and the web runtime build separately. [Source and credits](NOTICE.md) explains where the code comes from.

## Why Rust

Suppose you click a link, immediately go back and then close the tab. The response may still be in flight. The network worker must finish without writing into a destroyed view or replacing a newer page.

- **Memory safety.** Safe Rust checks ownership and borrowing when code compiles. In a traditional C or C++ implementation, developers must enforce more of those lifetime rules through design, review and testing.
- **Concurrency.** Workers transfer results through typed channels. The view and layout tree stay on the host thread. Rust checks which values may cross threads, while navigation tickets let Rustium reject a late response.
- **Control over resources.** Rust releases owned buffers when their last owner drops them. The host can manage image buffers and frame lifetimes without a tracing garbage collector for the engine itself. JavaScript has its own memory management.
- **A replaceable interface.** Cargo makes it practical to test the same engine in a desktop browser, a separate host and a command-line renderer. The engine can evolve independently of window controls.

The language alone cannot guarantee faster pages, lower memory use or secure browsing. This project uses native dependencies, including AWS-LC in the network stack, and platform-specific code. Performance and security still need measurement and review.

## Limits in 0.5.0

Use controlled test pages. Keep passwords, payment details and sensitive data out of the preview.

- Process isolation is incomplete. Complex sites can fail on unsupported web APIs, forms, timers or events.
- The viewport uses CPU painting and SDR. Animated images display a first frame. GPU and HDR experiments in the components do not describe the integrated renderer.
- Requests and images have size and count limits. An individual viewport is limited to 8,192 pixels per side and 10 million pixels total.
- The embedding API can change. There is no stable binary interface or Chrome extension support. [Test notes](TESTING.md) describe the checks performed.

## Permission and contributions

[Report a bug or submit a pull request](CONTRIBUTING.md). For other uses of covered code, [request permission](https://github.com/pramit-maity/Rustium/issues/new?title=Permission%20request). Explain the use, audience, distribution plan and whether you will charge. Issues are public, so leave out confidential details.

Pramit Maity may grant written permission for free, offer paid terms or decline. A request alone grants no permission. Unauthorized use, copying or distribution may lead to legal action under applicable law. [Rustium Permission License 1.0](LICENSE) applies to original Rustium work. [Existing licenses](NOTICE.md) remain in force for other material.

Based on Waypoint Browser by Pramit Maity and contributors  
https://github.com/pramit-maity/waypoint-browser
