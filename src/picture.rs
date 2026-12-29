//! Saves pictures of a few events to `target/pictures`, to be looked at:
//! `cargo test --release -- --ignored`

use crate::data::Data;
use crate::paint::{Moment, Painter};
use crate::show;

#[test]
#[ignore = "writes pictures"]
fn pictures() {
    let data = Data::load().unwrap();
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/pictures");
    std::fs::create_dir_all(&folder).unwrap();
    let mut painter = Painter::new(1920, 1080).unwrap();
    let shots = [
        ("Genesis 12:5", "call"),
        ("Exodus 14:21", "crossing"),
        ("Joshua 6:20", "jericho"),
        ("John 2:9", "cana"),
        ("Acts 28:16", "rome"),
    ];
    for (reference, name) in shots {
        let index = data
            .events
            .iter()
            .position(|e| e.reference == reference)
            .unwrap();
        let view = show::view_for(&data, &data.events[index], 16.0 / 9.0);
        let started = std::time::Instant::now();
        painter.paint(
            &data,
            &Moment {
                index,
                view,
                journey: 1.0,
                marker: 1.0,
                caption: 1.0,
                clock: 0.0,
            },
        );
        println!("{name}: {:?}", started.elapsed());
        painter
            .frame
            .save_png(folder.join(format!("{name}.png")))
            .unwrap();
    }
}
