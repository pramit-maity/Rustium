## Rustium 0.6.0

The Rustium engine now handles Waypoint navigation on Windows and Linux. The new reading view can present public content already in a page response and explain verification screens. The developer package includes an embedding example and a headless PNG host.

**Matched versions** · [Waypoint 0.7.0 · Rustium 0.6.0](https://github.com/pramit-maity/waypoint-browser/tree/0.7.0/COMPONENTS.json)

### Install

- **Windows x64** · [Download the per-user installer](https://github.com/pramit-maity/Rustium/releases/download/0.6.0/Rustium-0.6.0-Setup-x64.exe). Close the previous version first. Open the installed shortcut or run `rustium-shot.exe --self-test` from the installation folder in a terminal. Remove it in Settings → Apps → Installed apps.
- **Debian / Ubuntu amd64** · [Download the Debian package](https://github.com/pramit-maity/Rustium/releases/download/0.6.0/Rustium-0.6.0-amd64.deb), run `sudo apt install ./Rustium-0.6.0-amd64.deb` in the download folder, then run `rustium-shot --self-test`.
- **Portable** · Extract the Windows ZIP or Linux tar.xz and keep the files together. The [source ZIP](https://github.com/pramit-maity/Rustium/releases/download/0.6.0/Rustium-0.6.0-source.zip) and SHA256SUMS.txt are attached below.

### Limits

Video playback is unavailable. Google Search and Reddit can stop at verification. A public login page or a list of links does not establish full social app support. This package provides the headless host and library. Waypoint supplies the interactive desktop interface. The earlier reference GUI remains available in 0.5.0.

Development preview for public test data. The Windows binaries are unsigned. Avoid private accounts and sensitive data. Review the [source and license](https://github.com/pramit-maity/Rustium/tree/0.6.0) before using or distributing the code.

[Read the embedding guide](https://github.com/pramit-maity/Rustium/blob/0.6.0/EMBEDDING.md) before integrating the engine. Inspection and contributions are welcome under the existing [permission license](https://github.com/pramit-maity/Rustium/blob/0.6.0/LICENSE).
