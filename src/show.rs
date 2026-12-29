//! Which event is showing, how long it has, and where the map is looking.

use crate::data::{Data, Event, Point, Stop};

/// Pace 1 is the most leisurely and 5 the briskest.
pub const PACES: [(&str, f32); 5] = [
    ("Very leisurely", 1.9),
    ("Leisurely", 1.4),
    ("Normal", 1.0),
    ("Brisk", 0.75),
    ("Very brisk", 0.55),
];

pub const TESTAMENTS: [(&str, &str); 3] = [
    ("Old and New Testament", "both"),
    ("Old Testament", "ot"),
    ("New Testament", "nt"),
];

pub const RESUME: &str = "resume";
pub const RANDOM: &str = "random";

pub fn shown(event: &Event, testament: &str) -> bool {
    testament == "both" || (testament == "nt") == event.nt
}

/// The books of the chosen testament, in order.
pub fn books<'a>(data: &'a Data, testament: &str) -> Vec<&'a str> {
    let mut books: Vec<&str> = data
        .events
        .iter()
        .filter(|e| shown(e, testament))
        .map(Event::book)
        .collect();
    books.dedup();
    books
}

/// The first event at or after `from` that is being shown, going round to the start.
pub fn allowed(data: &Data, from: usize, testament: &str) -> usize {
    let n = data.events.len();
    (0..n)
        .map(|step| (from + step) % n)
        .find(|&i| shown(&data.events[i], testament))
        .unwrap_or(0)
}

/// Where to begin. `left_off` is the reference of the event last shown, and `dice` picks a
/// random book.
pub fn starting(data: &Data, testament: &str, start: &str, left_off: &str, dice: u64) -> usize {
    let books = books(data, testament);
    let book = if start == RANDOM && !books.is_empty() {
        books[(dice % books.len() as u64) as usize]
    } else {
        start
    };
    let first = data
        .events
        .iter()
        .position(|e| e.book() == book && shown(e, testament));
    let found = first.or_else(|| data.events.iter().position(|e| e.reference == left_off));
    allowed(data, found.unwrap_or(0), testament)
}

/// How long an event takes, in seconds: the glide, then any journey being drawn, and only then
/// the time to read and look around.
#[derive(Clone, Copy)]
pub struct Timing {
    pub travel: f32,
    pub draw: f32,
    pub read: f32,
}

impl Timing {
    pub fn total(self) -> f32 {
        self.travel + self.draw + self.read
    }
}

pub fn timing(data: &Data, event: &Event, pace: i32) -> Timing {
    let factor = PACES[(pace.clamp(1, 5) - 1) as usize].1;
    // Movement changes less with pace than reading time does.
    let moving = factor.sqrt();
    let verse = data.verses.get(&event.reference).map_or("", String::as_str);
    let words = [event.title.as_str(), &event.text, verse]
        .iter()
        .map(|s| s.split_whitespace().count())
        .sum::<usize>();
    Timing {
        travel: 4.5 * moving,
        draw: if event.route.len() > 1 { 5.0 } else { 1.0 } * moving,
        read: (9.0 + 0.35 * words as f32) * factor,
    }
}

/// What the map is looking at: a centre, and a width in degrees of longitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub x: f32,
    pub y: f32,
    pub w: f32,
}

pub const OPENING: View = View {
    x: 38.0,
    y: 33.0,
    w: 30.0,
};

/// The stops of an event's journey as longitudes and latitudes.
pub fn route(data: &Data, event: &Event) -> Vec<Point> {
    event
        .route
        .iter()
        .filter_map(|stop| match stop {
            Stop::At(point) => Some(*point),
            Stop::Place(key) => data.places.get(key).map(|p| [p.lon, p.lat]),
        })
        .collect()
}

/// The view that frames an event on a screen `aspect` times as wide as it is high.
pub fn view_for(data: &Data, event: &Event, aspect: f32) -> View {
    let points = route(data, event);
    let range = |i: usize| {
        points
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[i]), b.max(p[i])))
    };
    let ((west, east), (south, north)) = (range(0), range(1));
    let (x, y) = ((west + east) / 2.0, (south + north) / 2.0);
    let tall = (north - south) * aspect / y.to_radians().cos();
    let wide = (east - west).max(tall) * 1.7;
    let debated = data.places.get(event.place()).is_some_and(|p| p.doubt == 2);
    let least = if debated { 7.0 } else { 4.5 };
    let w = event.span.unwrap_or_else(|| wide.clamp(least, 48.0));
    // Leave room for the caption.
    View {
        x,
        y: y - w / aspect * 0.07,
        w,
    }
}

fn ease(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Where the glide from one view to another has got to, `t` running from 0 to 1.
pub fn between(from: View, to: View, t: f32) -> View {
    let p = ease(t.clamp(0.0, 1.0));
    // Pull back in the middle of a long glide so the eye can follow it.
    let lift = ((to.x - from.x).hypot(to.y - from.y) * 1.1 - from.w.max(to.w) * 0.4).max(0.0);
    View {
        x: from.x + (to.x - from.x) * p,
        y: from.y + (to.y - from.y) * p,
        w: (from.w.ln() * (1.0 - p) + to.w.ln() * p).exp()
            + lift * (std::f32::consts::PI * p).sin(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_testament_shows_its_own_books() {
        let data = Data::load().unwrap();
        assert_eq!(books(&data, "ot").first(), Some(&"Genesis"));
        assert_eq!(books(&data, "ot").last(), Some(&"Malachi"));
        assert_eq!(books(&data, "nt").first(), Some(&"Matthew"));
        assert_eq!(books(&data, "both").len(), 65);
    }

    #[test]
    fn starts_where_asked() {
        let data = Data::load().unwrap();
        let at = |i: usize| data.events[i].reference.as_str();
        let start = |t, s, left| at(starting(&data, t, s, left, 3));
        assert_eq!(start("both", RESUME, "Exodus 3:2"), "Exodus 3:2");
        assert_eq!(start("both", RESUME, ""), "Genesis 2:8");
        assert_eq!(start("nt", RESUME, "Exodus 3:2"), "Matthew 2:1");
        assert_eq!(start("both", "Ruth", "Exodus 3:2"), "Ruth 1:1");
        assert_eq!(start("both", RANDOM, ""), "Numbers 1:2");
    }

    #[test]
    fn reading_comes_after_moving_and_follows_the_pace() {
        let data = Data::load().unwrap();
        let event = &data.events[0];
        let slow = timing(&data, event, 1);
        let brisk = timing(&data, event, 5);
        assert!(slow.read > brisk.read * 3.0 && brisk.read > 5.0);
        assert!(slow.total() > slow.read + slow.travel);
    }

    #[test]
    fn a_glide_begins_and_ends_where_it_should() {
        let data = Data::load().unwrap();
        let to = view_for(&data, &data.events[0], 16.0 / 9.0);
        let end = between(OPENING, to, 1.0);
        assert!((end.x - to.x).abs() < 0.001 && (end.w - to.w).abs() < 0.001);
        assert_eq!(between(OPENING, to, 0.0).x, OPENING.x);
    }
}
