# BibleScreenSaver

A screen saver for Windows, written in Rust: an old-style map that shows where the events of the Bible took place, from
Genesis to Jude. The map glides from place to place, draws the journeys, names what stands nearby and leaves time to read
each caption and look around. The map is on the main monitor, and the others go dark. References, captions and locations
are approximate, and places that are traditional or debated are marked as such.

<p align="center">
  <a href="https://github.com/CodeGator/BibleScreenSaver/actions/workflows/check.yml?query=branch%3Amain"><img alt="Check status" src="https://img.shields.io/github/actions/workflow/status/CodeGator/BibleScreenSaver/check.yml?branch=main&style=flat-square&label=check&labelColor=16222c&logo=github&logoColor=white"></a>
  <a href="https://github.com/CodeGator/BibleScreenSaver/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/CodeGator/BibleScreenSaver?style=flat-square&label=release&labelColor=16222c&color=fad21e"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-fad21e?style=flat-square&labelColor=16222c"></a>
  <br>
  <img alt="Runs on Windows x64" src="https://img.shields.io/badge/runs%20on-Windows%20x64-fad21e?style=flat-square&labelColor=16222c">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-fad21e?style=flat-square&labelColor=16222c&logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="https://github.com/CodeGator/BibleScreenSaver/releases/latest"><img alt="Download BibleScreenSaver for Windows" height="40" src="https://img.shields.io/badge/Download%20for%20Windows-16222c?style=for-the-badge"></a>
</p>

![The crossing of the Red Sea](docs/images/map.png)

## Install

There is no release yet; until there is, build it as below. From then on, download the `.msi` from the
[latest release](https://github.com/CodeGator/BibleScreenSaver/releases/latest) and run it,
then choose **BibleScreenSaver** in Windows' screen saver settings. The
installer is not code-signed, so Windows may warn before running it.

## Build

```powershell
cargo build --release
Copy-Item target\release\BibleScreenSaver.exe target\release\BibleScreenSaver.scr
```

Copy `BibleScreenSaver.scr` somewhere permanent, then right click it and choose
**Install**. Windows runs the file from where it is.

To build the installer (`.msi`), run `tools\build-installer.ps1`. It needs the WiX Toolset v5.
The installer is not code-signed, so Windows may warn before running it.

## Switches

| Switch | Does |
| --- | --- |
| `/s` | Run full screen on every monitor |
| `/p <handle>` | Draw in the preview box |
| `/c` or none | Show the settings |

## Where things are

| Path | Holds |
| --- | --- |
| `data/events.json` | The events, in order, with their captions |
| `data/places.json` | Where each place is, and how certain that is |
| `data/scenery.json` | Landmarks, roads, deserts, hills and region names |
| `data/geo.json` | Coastlines, lakes and rivers |
| `data/verses.json` | Verse text, if any, with its copyright notice |
| `src/data.rs` | Reading the data |
| `src/show.rs` | Which event is up, how long it has and where the map looks |
| `src/paint.rs`, `text.rs` | Drawing and lettering |
| `src/scene.rs`, `src/blit.wgsl` | Putting the drawing on the screen |
| `src/gpu.rs` | The graphics device |
| `src/saver.rs` | Windows, timer and input |
| `src/solo.rs` | Keeps CodeGator screen savers from running on top of one another |
| `src/host.rs` | Whether the computer is on its battery |
| `src/settings.rs` | The Settings dialog |
| `src/options.rs` | Settings stored in the registry |
| `src/picture.rs` | Saves pictures of a few events: `cargo test --release -- --ignored` |

The lettering uses Palatino Linotype, or Georgia, as installed with Windows. No font is included.

## Settings

| Setting | Does |
| --- | --- |
| Show | The Old Testament, the New Testament or both |
| Start with | Where you left off, a random book, or a particular book, where every run then begins |
| Quality | Low, Medium or High. Choose a lower one if it stutters or the computer runs hot |
| Go Dark After | 15 minutes, 30 minutes, 1 hour, or never, to protect the display |
| Pace | From 1, leisurely, to 5, brisk: how long there is to read each event |
| Dim and slow down on battery | Dimmer, and half as much work, while unplugged |

<img alt="The Settings window" src="docs/images/settings.png" width="304">

## Battery

With **Dim and slow down on battery**, the screen saver is dimmer, coarser and draws half as often
while the computer is unplugged.

## Verse text

`data/verses.json` is empty. Add only text you are licensed to use. The NIV has conditions set by
Biblica, and it cannot be covered by this project's MIT license.

## Credits

Coastlines, lakes and rivers are from [Natural Earth](https://www.naturalearthdata.com), public
domain. The Windows code started as a copy of CodeGator's MapScreenSaver (MIT).

## License

MIT; see [LICENSE](LICENSE).

Copyright (c) 2026 CodeGator
