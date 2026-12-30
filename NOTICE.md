# Rustium 0.5.0 · Source and rights

Based on Waypoint Browser by Pramit Maity and contributors  
https://github.com/pramit-maity/waypoint-browser

Rustium extracts the browser core from [Waypoint 0.5.0](https://github.com/pramit-maity/waypoint-browser/tree/790ef1096cffa7e306ed23af9202d04d077b530b). It adds an embedding API, a configurable desktop example, a headless PNG renderer and an independent host example. The Waypoint project remains a separate browser.

| Material | Applicable terms |
| --- | --- |
| Original Rustium code in `rustium.rs`, `reference.rs`, `brand.rs`, `snapshot.rs`, `example.rs` and `Starter.toml`, new portions of the package configuration and library entry point, and new documentation | [Rustium Permission License 1.0](LICENSE) |
| Waypoint material in the manifest and library, and the adapted `bridge.rs`, `checks.rs`, `demo.rs`, `desktop.rs`, `image_worker.rs`, `live.rs`, `nav.rs`, `net.rs`, `page.rs` and `profile.rs` | [Waypoint Community License 1.0](WAYPOINT-LICENSE.txt). Changes include crate paths, profile identity, start page text, branding, navigation integration and tests. The screenshots depict that interface and artwork. |
| Waypoint Storage | [MIT license](https://github.com/pramit-maity/waypoint-storage/blob/afdd30cf06c0af504e9045596bd3f23897d6b141/LICENSE) |
| Noto font files | [Font notices](NOTO-LICENSE.txt) |
| Git dependencies, third-party sources, vendored libraries, tests and other assets | Their own notices and licenses apply. See the pinned source revisions in [Cargo.toml](Cargo.toml) and [Cargo.lock](Cargo.lock). |

[Third-party notices](THIRD-PARTY.txt) collects Waypoint's notices across the twelve components. Some apply only to optional components or tools. Check the notices for the exact build you intend to distribute. A grant from Pramit Maity covers only rights he can grant. Retain the applicable notices and secure any other permissions needed for your use.

Rustium is independent of the Chromium project. No affiliation or endorsement is implied.
