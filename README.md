# BibleScreenSaver

A screen saver for Windows that shows where the events of the Bible took place, from Genesis to
Jude, on an old-style map.

## Build

```powershell
cargo build --release
Copy-Item target\release\BibleScreenSaver.exe target\release\BibleScreenSaver.scr
```

Copy `BibleScreenSaver.scr` somewhere permanent, then right click it and choose **Install**.

## Settings

| Setting | Does |
| --- | --- |
| Show | Old Testament, New Testament or both |
| Start with | Where you left off, a random book, or a particular book |
| Quality | Lower it if the picture stutters |
| Go Dark After | Protects the display on long breaks |
| Pace | How long there is to read each event |
| Dim and slow down on battery | Saves power while unplugged |

A particular book chosen under **Start with** is where every run begins.

## Where things are

| Path | Holds |
| --- | --- |
| `data/events.json` | The events, in order, with their captions |
| `data/places.json` | Where each place is, and how certain that is |
| `data/scenery.json` | Landmarks, roads, deserts, hills and region names |
| `data/geo.json` | Coastlines, lakes and rivers |
| `data/verses.json` | Verse text, if any, with its copyright notice |
| `src/paint.rs` | Drawing |
| `src/show.rs` | Order, timing and camera |
| `docs/prototype/biblemap.html` | The browser prototype this grew from |

`cargo test --release -- --ignored` saves pictures of a few events to `target/pictures`.

## Verse text

`data/verses.json` is empty. Add only text you are licensed to use; the NIV has conditions set by
Biblica, and it cannot be covered by this project's MIT license.

## Credits

Coastlines, lakes and rivers are from [Natural Earth](https://www.naturalearthdata.com), public
domain. The Windows code started as a copy of CodeGator's MapScreenSaver (MIT). References,
captions and locations are approximate and want checking.
