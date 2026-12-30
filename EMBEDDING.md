# Build a browser with Rustium

[Return to Rustium](README.md) · [API source](rustium.rs) · [Request permission](https://github.com/pramit-maity/Rustium/issues/new?title=Permission%20request)

The examples below are free to run locally for evaluation or contribution. Before developing a separate product with the covered code, [obtain written permission](LICENSE). This applies even if your browser will be free.

## Start with a desktop window

Follow the [build steps](README.md#build-the-preview) once. Then edit [brand.rs](brand.rs) to change the title, initial URL, accent colour and profile folder. Choose a unique folder name to avoid opening someone else's profile. Run `cargo run --locked --bin rustium` again.

The reference browser has a separate profile from Waypoint. [reference.rs](reference.rs) handles process startup, [desktop.rs](desktop.rs) owns the UI and [profile.rs](profile.rs) persists bookmarks and preferences. To change the built-in page itself, edit [demo.rs](demo.rs). The four local routes keep the `waypoint://start/` scheme for compatibility with the existing page assets.

## Start with your own Rust application

The [starter manifest](Starter.toml) selects the engine without the reference window. It includes the layout patches because Cargo reads dependency overrides from the root workspace. The [sample host](example.rs) opens one document, reads its title and links and requests an RGBA frame.

From the Rustium checkout, run these commands in Git Bash or a POSIX shell. Use an empty sibling directory called `my-browser`. This assumes the engine checkout is named `Rustium` and both builds use Cargo's default target directories.

```sh
mkdir ../my-browser
cp Starter.toml ../my-browser/Cargo.toml
cp example.rs ../my-browser/main.rs
cp Cargo.lock ../my-browser/Cargo.lock
cargo build --locked --no-default-features --bin waypoint-image --target-dir ../my-browser/target
cd ../my-browser
cargo run
```

The first run adjusts the copied lockfile for the new root package. Keep the resulting lockfile and use `cargo run --locked` thereafter. The worker must be next to the host executable. If you build for release, use `--release` for both commands. The starter prints a title, frame dimensions and link count. It does not create a window.

## Drive a view

```rust
use rustium::{Engine, Frame, Result};
use std::time::Duration;

fn first_frame(engine: &Engine) -> Result<Frame> {
    let mut view = engine.view([1280, 720])?;
    view.navigate("waypoint://start/")?;
    view.settle(Duration::from_secs(30))?;
    view.frame()
}
```

Keep a generous stack for layout work. Both runnable examples use a 24 MiB host thread. A windowed host should keep each view alive on its UI thread.

| Host action | Rustium call |
| --- | --- |
| Start a session | Create an `Engine::default()` per profile. Clones share network state. |
| Open a tab | Call `engine.view([width, height])`, then `navigate`. Each view has its own history. |
| Drive the UI | Call `poll()` regularly and when `needs_poll()` is true. Process `Loaded`, `DocumentChanged`, `Idle` and errors. Reserve blocking `settle` for snapshots and tests. |
| Present an image | When `needs_frame()` is true, call `frame()`. Upload the premultiplied RGBA buffer using its pixel size and four bytes per pixel. |
| Handle input | Forward `resize`, `scroll`, `hover` and `click`. A returned link belongs to the host. Respect `new_tab` and call `navigate(&link.href)` on the chosen view. |
| Control navigation | Use `back`, `forward`, `stop` and `reload`. Check `can_back` and `can_forward` first. |

## Optional JavaScript

Build the separate runtime from the matching Waypoint sources. From the Rustium directory, run the following once. The two Cargo graphs use different ICU versions.

```sh
git clone --depth 1 --branch 0.5.0 https://github.com/pramit-maity/waypoint-browser.git ../waypoint-runtime-src
cargo build --locked --manifest-path ../waypoint-runtime-src/components/browser-runtime/Cargo.toml --target-dir target
cargo run --locked --bin rustium-shot -- --with-runtime
```

The check exercises script startup, two click events and private storage. Place `waypoint-runtime` beside each host that needs it. On Windows the worker names end in `.exe`. Select **Library → Settings → Run JavaScript on new pages** in the reference shell, or use `Engine::new(true)` in your host. A script worker does not provide complete process isolation. Use controlled test documents.

## Maintaining the Waypoint integration

Waypoint uses the same [rustium.rs](https://github.com/pramit-maity/waypoint-browser/blob/main/components/browser-shell/src/rustium.rs) against its own source tree. Compare the files when making changes and test both projects. The shared `commit_navigation` helper checks the tab ticket, loads the new page and updates history. `render_source` provides the rendering entry point for Waypoint's CLI. The engine repository and Waypoint are versioned separately, so updating one repository does not change the other.
