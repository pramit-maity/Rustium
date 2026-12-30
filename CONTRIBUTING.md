# Contributing to Rustium

You can inspect, build, run tests, report bugs and submit changes for free. Before contributing, read [the license](LICENSE) and [file ownership notes](NOTICE.md). A permission request is only needed for uses beyond the free grant.

## Report a problem

Open an [issue](https://github.com/pramit-maity/Rustium/issues/new) with your OS, Rust version, commit, test steps, expected outcome and observed result. A short, public HTML page helps us reproduce rendering bugs. Remove cookies, credentials, profile data and private URLs. Do not post exploitable security details publicly.

## Send a change

1. Fork this repository and create a branch for one change.
2. Build the image worker with `cargo build --locked`. Run `cargo test --locked` and `cargo run --locked --bin rustium-shot -- --self-test`.
3. Add a regression test or a small example. For UI changes, include before and after screenshots. For changes to `rustium.rs`, mention any corresponding Waypoint integration work.
4. Open a pull request to `main`. Explain why the change helps, what you tested and which platforms you could not test. Keep existing attribution and identify any new dependencies and licenses.

You retain ownership of your original contributions. Section 4 of the [Rustium license](LICENSE) grants Pramit Maity rights to include and sublicense original submissions under that license, including in paid integrations. Changes to separately licensed files follow their existing terms. Submit only work you have the right to contribute.

## Product use

[Request written permission](https://github.com/pramit-maity/Rustium/issues/new?title=Permission%20request) before using covered Rustium code in another browser, service or product. Include the intended use, audience, distribution plan and whether you plan to charge. Issues are public. Leave out confidential information. Permission may be free, paid or declined.
