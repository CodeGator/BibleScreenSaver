//! Draws the map, the journey and the caption.

use crate::data::{Data, Point};
use crate::show::{self, View};
use crate::text::{Face, Type};
use tiny_skia::*;

type Rgb = [u8; 3];

const SEA: Rgb = [0x9d, 0xb4, 0xa3];
const LAND: Rgb = [0xd9, 0xc3, 0x93];
const INK: Rgb = [0x5c, 0x45, 0x26];
const DARK_INK: Rgb = [0x3d, 0x24, 0x10];
const RED: Rgb = [0x8c, 0x2f, 0x1b];
const RIVER: Rgb = [0x5f, 0x84, 0x80];
const LAKE: Rgb = [0x8a, 0xa9, 0x9d];
const VISITED: Rgb = [0x6b, 0x4f, 0x2a];
const PAPER: Rgb = [242, 230, 196];

/// Names that belong to the Old Testament only.
const OLD_NAMES: [&str; 6] = ["CANAAN", "MESOPOTAMIA", "ASSYRIA", "MIDIAN", "EDOM", "MOAB"];
const OLD_LANDMARKS: [&str; 7] = [
    "Nineveh",
    "Ashur",
    "Mari",
    "Ebla",
    "Ugarit",
    "Ziggurat",
    "Oaks of Mamre",
];

fn paint(color: Rgb, alpha: f32) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8(
        color[0],
        color[1],
        color[2],
        (alpha.clamp(0.0, 1.0) * 255.0) as u8,
    );
    paint.anti_alias = true;
    paint
}

fn pen(width: f32, dash: &[f32]) -> Stroke {
    Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        dash: (!dash.is_empty())
            .then(|| StrokeDash::new(dash.to_vec(), 0.0))
            .flatten(),
        ..Default::default()
    }
}

fn line_through(points: &[(f32, f32)], closed: bool) -> Option<Path> {
    let mut path = PathBuilder::new();
    let (first, rest) = points.split_first()?;
    path.move_to(first.0, first.1);
    for p in rest {
        path.line_to(p.0, p.1);
    }
    if closed {
        path.close();
    }
    path.finish()
}

fn circle(x: f32, y: f32, r: f32) -> Option<Path> {
    PathBuilder::from_circle(x, y, r)
}

/// The part of a ring inside a box, so that nothing far off the screen reaches the drawing.
fn clip_ring(ring: &[(f32, f32)], min: (f32, f32), max: (f32, f32)) -> Vec<(f32, f32)> {
    let mut ring = ring.to_vec();
    for (axis, limit, keep_above) in [
        (0, min.0, true),
        (0, max.0, false),
        (1, min.1, true),
        (1, max.1, false),
    ] {
        let value = |p: (f32, f32)| if axis == 0 { p.0 } else { p.1 };
        let inside = |p| {
            if keep_above {
                value(p) >= limit
            } else {
                value(p) <= limit
            }
        };
        let mut out = Vec::with_capacity(ring.len());
        for (i, &b) in ring.iter().enumerate() {
            let a = ring[(i + ring.len() - 1) % ring.len()];
            if inside(a) != inside(b) {
                let t = (limit - value(a)) / (value(b) - value(a));
                out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
            }
            if inside(b) {
                out.push(b);
            }
        }
        ring = out;
    }
    ring
}

/// Turns longitude and latitude into pixels.
#[derive(Clone, Copy)]
struct Lens {
    view: View,
    scale: f32,
    squeeze: f32,
    width: f32,
    height: f32,
}

impl Lens {
    fn new(view: View, width: f32, height: f32) -> Self {
        let squeeze = view.y.to_radians().cos();
        Self {
            view,
            scale: width / (view.w * squeeze),
            squeeze,
            width,
            height,
        }
    }

    fn at(&self, [lon, lat]: Point) -> (f32, f32) {
        (
            (lon - self.view.x) * self.scale * self.squeeze + self.width / 2.0,
            (self.view.y - lat) * self.scale + self.height / 2.0,
        )
    }

    fn off(&self, (x, y): (f32, f32)) -> bool {
        x < -30.0 || x > self.width + 30.0 || y < -30.0 || y > self.height + 30.0
    }
}

/// Screen boxes already spoken for, so that names never pile up.
#[derive(Default)]
struct Taken(Vec<[f32; 4]>);

impl Taken {
    fn hold(&mut self, area: [f32; 4]) {
        self.0.push(area);
    }

    fn claim(&mut self, [x1, y1, x2, y2]: [f32; 4]) -> bool {
        let free = !self
            .0
            .iter()
            .any(|t| x1 < t[2] && x2 > t[0] && y1 < t[3] && y2 > t[1]);
        if free {
            self.0.push([x1, y1, x2, y2]);
        }
        free
    }
}

#[derive(Clone, Copy)]
enum Align {
    Left,
    Center,
    Right,
}

/// What a frame shows: the event, where the map looks, and how far the animations have got.
pub struct Moment {
    pub index: usize,
    pub view: View,
    /// How much of the journey has been drawn.
    pub journey: f32,
    /// How clearly the marker and the caption show.
    pub marker: f32,
    pub caption: f32,
    /// Seconds, for the marker's slow pulse.
    pub clock: f32,
}

pub struct Painter {
    pub frame: Pixmap,
    /// The map without the journey, marker and caption, kept while the view holds still.
    ground: Pixmap,
    drawn: Option<(usize, View)>,
    grain: Pixmap,
    lettering: Type,
    /// A pixel on a 720 row screen.
    unit: f32,
}

impl Painter {
    pub fn new(width: u32, height: u32) -> Result<Self, String> {
        let make = |w, h| Pixmap::new(w, h).ok_or("The picture is too large to draw.");
        // A tile of paper: the land's colour, speckled.
        let mut grain = make(256, 256)?;
        grain.fill(Color::from_rgba8(LAND[0], LAND[1], LAND[2], 255));
        let mut seed = 11_u64;
        let mut random = move || {
            seed = seed * 16807 % 2_147_483_647;
            seed as f32 / 2_147_483_647.0
        };
        for _ in 0..2600 {
            let speck = if random() < 0.5 {
                paint([90, 60, 25], 0.07)
            } else {
                paint([255, 245, 210], 0.09)
            };
            if let Some(path) = circle(random() * 256.0, random() * 256.0, 0.5 + random() * 1.8) {
                grain.fill_path(
                    &path,
                    &speck,
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }
        }
        Ok(Self {
            frame: make(width, height)?,
            ground: make(width, height)?,
            drawn: None,
            grain,
            lettering: Type::load()?,
            unit: (width as f32 / 1280.0).min(height as f32 / 720.0).max(0.6),
        })
    }

    pub fn paint(&mut self, data: &Data, moment: &Moment) {
        if self.drawn != Some((moment.index, moment.view)) {
            self.draw_ground(data, moment);
            self.drawn = Some((moment.index, moment.view));
        }
        self.frame.data_mut().copy_from_slice(self.ground.data());
        let lens = self.lens(moment.view);
        let event = &data.events[moment.index];
        if event.route.len() > 1 {
            let points: Vec<_> = show::route(data, event)
                .into_iter()
                .map(|p| lens.at(p))
                .collect();
            self.draw_journey(&points, moment.journey);
        }
        self.draw_marker(data, moment, lens);
        self.draw_caption(data, moment);
        self.draw_counter(data, moment.index);
    }

    fn lens(&self, view: View) -> Lens {
        Lens::new(view, self.frame.width() as f32, self.frame.height() as f32)
    }

    fn draw_ground(&mut self, data: &Data, moment: &Moment) {
        let lens = self.lens(moment.view);
        let u = self.unit;
        let event = &data.events[moment.index];
        let none = Transform::identity();
        let margin = 60.0;
        let (min, max) = (
            (-margin, -margin),
            (lens.width + margin, lens.height + margin),
        );
        let rings = |shapes: &[Vec<Point>]| {
            let mut path = PathBuilder::new();
            for shape in shapes {
                let points: Vec<_> = shape.iter().map(|&p| lens.at(p)).collect();
                if let Some(ring) = line_through(&clip_ring(&points, min, max), true) {
                    path.push_path(&ring);
                }
            }
            path.finish()
        };
        /// The stretches of a line that come near the screen.
        fn stretches(lens: &Lens, line: &[Point]) -> Option<Path> {
            let mut path = PathBuilder::new();
            let mut joined = false;
            for pair in line.windows(2) {
                let (a, b) = (lens.at(pair[0]), lens.at(pair[1]));
                let near = a.0.max(b.0) > -30.0
                    && a.0.min(b.0) < lens.width + 30.0
                    && a.1.max(b.1) > -30.0
                    && a.1.min(b.1) < lens.height + 30.0;
                if near {
                    if !joined {
                        path.move_to(a.0, a.1);
                    }
                    path.line_to(b.0, b.1);
                }
                joined = near;
            }
            path.finish()
        }

        let ground = &mut self.ground;
        let [r, g, b] = SEA;
        ground.fill(Color::from_rgba8(r, g, b, 255));
        if let Some(land) = rings(&data.land) {
            ground.stroke_path(
                &land,
                &paint([70, 105, 100], 0.22),
                &pen(12.0 * u, &[]),
                none,
                None,
            );
            ground.fill_path(&land, &paint(LAND, 1.0), FillRule::EvenOdd, none, None);
            speckle(ground, &self.grain);
            ground.stroke_path(&land, &paint(INK, 1.0), &pen(1.3 * u, &[]), none, None);

            let dune = (lens.scale * 0.02).clamp(2.0, 7.0) * u;
            let mut dunes = PathBuilder::new();
            let mut dots = PathBuilder::new();
            for &[lon, lat, kind] in &data.sands {
                let (x, y) = lens.at([lon, lat]);
                if lens.off((x, y)) {
                    continue;
                }
                if kind < 0.25 {
                    dunes.move_to(x - dune * 1.5, y);
                    dunes.quad_to(x, y - dune, x + dune * 1.5, y);
                    dunes.quad_to(x + dune * 2.2, y + dune * 0.5, x + dune * 3.0, y);
                } else if let Some(dot) = Rect::from_xywh(x, y, 1.6 * u, 1.6 * u) {
                    dots.push_rect(dot);
                }
            }
            let size = (lens.scale * 0.05).clamp(4.0, 13.0) * u;
            let mut hills = PathBuilder::new();
            for &[lon, lat, s] in &data.hills {
                let (x, y) = lens.at([lon, lat]);
                if !lens.off((x, y)) {
                    let r = size * s;
                    hills.move_to(x - r, y);
                    hills.quad_to(x, y - r * 1.6, x + r, y);
                }
            }
            if let Some(path) = dunes.finish() {
                ground.stroke_path(
                    &path,
                    &paint([150, 105, 50], 0.45),
                    &pen(u, &[]),
                    none,
                    None,
                );
            }
            if let Some(path) = dots.finish() {
                ground.fill_path(
                    &path,
                    &paint([130, 90, 45], 0.4),
                    FillRule::Winding,
                    none,
                    None,
                );
            }
            if let Some(path) = hills.finish() {
                ground.stroke_path(
                    &path,
                    &paint([105, 75, 38], 0.55),
                    &pen(1.2 * u, &[]),
                    none,
                    None,
                );
            }
        }

        let river = pen((lens.scale * 0.012).clamp(1.2, 4.0) * u, &[]);
        for line in &data.rivers {
            if let Some(path) = stretches(&lens, line) {
                ground.stroke_path(&path, &paint(RIVER, 1.0), &river, none, None);
            }
        }
        if let Some(lakes) = rings(&data.lakes) {
            ground.fill_path(&lakes, &paint(LAKE, 1.0), FillRule::EvenOdd, none, None);
            ground.stroke_path(&lakes, &paint(INK, 1.0), &pen(1.1 * u, &[]), none, None);
        }
        let road = pen(1.6 * u, &[2.0 * u, 6.0 * u]);
        for (_, line) in &data.roads {
            if let Some(path) = stretches(&lens, line) {
                ground.stroke_path(&path, &paint([115, 80, 40], 0.5), &road, none, None);
            }
        }

        for label in &data.labels {
            let [narrowest, widest] = label.views;
            let strength =
                ((moment.view.w - narrowest).min(widest - moment.view.w) / 1.5).clamp(0.0, 1.0);
            let old = OLD_NAMES.contains(&label.text.as_str());
            if strength == 0.0 || (label.nt_only && !event.nt) || (event.nt && old) {
                continue;
            }
            let (x, y) = lens.at(label.at);
            let colour = paint([92, 66, 32], 0.6 * strength);
            if label.text == label.text.to_uppercase() {
                spaced(
                    ground,
                    &self.lettering,
                    &label.text,
                    22.0 * u,
                    5.0 * u,
                    (x, y),
                    &colour,
                );
            } else {
                write(
                    ground,
                    &self.lettering,
                    &label.text,
                    16.0 * u,
                    Face::Italic,
                    (x, y),
                    Align::Center,
                    &colour,
                );
            }
        }

        self.draw_surroundings(data, moment, lens);
    }

    /// The places already visited in this book, and the landmarks.
    fn draw_surroundings(&mut self, data: &Data, moment: &Moment, lens: Lens) {
        let u = self.unit;
        let event = &data.events[moment.index];
        let mut taken = Taken::default();
        // The corner counter's place.
        taken.hold([lens.width - 180.0 * u, 0.0, lens.width, 40.0 * u]);
        let key = event.place();
        let Some(here) = data.places.get(key) else {
            return;
        };
        let (cx, cy) = lens.at([here.lon, here.lat]);
        // The event's own name and marker come first.
        taken.hold([cx - 80.0 * u, cy - 52.0 * u, cx + 80.0 * u, cy + 44.0 * u]);

        let mut seen: Vec<&str> = vec![];
        for past in data.events[..moment.index].iter().rev() {
            if past.book() == event.book() && past.place() != key && !seen.contains(&past.place()) {
                seen.push(past.place());
            }
        }

        // Name where a journey starts, unless that is already a visited place.
        let route = show::route(data, event);
        let start = match event.route.first() {
            Some(crate::data::Stop::Place(start)) if event.route.len() > 1 => Some(start.as_str()),
            _ => None,
        };
        let start_name = start
            .and_then(|s| data.places.get(s))
            .map(|p| p.name.as_str());
        if let (Some(start), Some(name), Some(&first)) = (start, start_name, route.first())
            && !seen.contains(&start)
            && start != key
        {
            let (x, y) = lens.at(first);
            let size = 16.0 * u;
            let width = self.lettering.width(name, size, Face::Roman);
            taken.hold([x - 6.0 * u, y - 11.0 * u, x + 9.0 * u + width, y + 11.0 * u]);
            halo(
                &mut self.ground,
                &self.lettering,
                name,
                size,
                Face::Roman,
                (x + 9.0 * u, y),
                Align::Left,
                DARK_INK,
                u,
                1.0,
            );
        }

        let shown: Vec<_> = data
            .landmarks
            .iter()
            .filter(|m| moment.view.w < m.4 * 1.4)
            .filter(|m| !(event.nt && OLD_LANDMARKS.contains(&m.3.as_str())))
            .collect();

        for name in seen.iter().filter_map(|k| data.places.get(*k)) {
            let (x, y) = lens.at([name.lon, name.lat]);
            let pictured = shown.iter().any(|m| m.3 == name.name);
            let gap = if pictured { 19.0 } else { 8.0 } * u;
            let size = 14.0 * u;
            let width = self.lettering.width(&name.name, size, Face::Roman);
            if !taken.claim([x - 4.0 * u, y - 9.0 * u, x + gap + width, y + 9.0 * u]) {
                continue;
            }
            if let Some(dot) = circle(x, y, 3.0 * u) {
                self.ground.fill_path(
                    &dot,
                    &paint(VISITED, 1.0),
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }
            halo(
                &mut self.ground,
                &self.lettering,
                &name.name,
                size,
                Face::Roman,
                (x + gap, y),
                Align::Left,
                VISITED,
                u,
                1.0,
            );
        }

        let named: Vec<&str> = seen
            .iter()
            .chain([&key])
            .filter_map(|k| data.places.get(*k))
            .map(|p| p.name.as_str())
            .chain(start_name)
            .collect();
        let size = (lens.scale * 0.06).clamp(7.0, 12.0) * u;
        let mut placed = vec![];
        for mark in shown {
            let (mut x, mut y) = lens.at([mark.1, mark.2]);
            if lens.off((x, y)) {
                continue;
            }
            // A landmark standing where the event is moves aside, clear of the marker.
            if (x - cx).hypot(y - cy) < 28.0 * u {
                (x, y) = (cx - 34.0 * u, cy + 4.0 * u);
            }
            glyph(&mut self.ground, &mark.0, x, y, size, u);
            taken.hold([x - size, y - size, x + size, y + size]);
            placed.push((mark, x, y));
        }
        let small = 13.0 * u;
        for (mark, x, y) in placed {
            let name = mark.3.as_str();
            if moment.view.w > mark.4 || named.contains(&name.trim_end_matches(" (trad.)")) {
                continue;
            }
            let width = self.lettering.width(name, small, Face::Italic);
            let gap = size * 1.6;
            let spots = [
                (Align::Left, x + gap, y, x + gap),
                (Align::Right, x - gap, y, x - gap - width),
                (Align::Center, x, y + size + 9.0 * u, x - width / 2.0),
            ];
            for (align, sx, sy, left) in spots {
                if taken.claim([left, sy - 8.0 * u, left + width, sy + 8.0 * u]) {
                    halo(
                        &mut self.ground,
                        &self.lettering,
                        name,
                        small,
                        Face::Italic,
                        (sx, sy),
                        align,
                        [0x4a, 0x33, 0x18],
                        u,
                        1.0,
                    );
                    break;
                }
            }
        }

        if moment.view.w > 9.0 {
            return;
        }
        for (name, line) in &data.roads {
            let width = self.lettering.width(name, small, Face::Italic);
            for pair in line.windows(2) {
                let middle = [
                    (pair[0][0] + pair[1][0]) / 2.0,
                    (pair[0][1] + pair[1][1]) / 2.0,
                ];
                let (x, y) = lens.at(middle);
                if !lens.off((x, y))
                    && taken.claim([x - width / 2.0, y - 8.0 * u, x + width / 2.0, y + 8.0 * u])
                {
                    halo(
                        &mut self.ground,
                        &self.lettering,
                        name,
                        small,
                        Face::Italic,
                        (x, y),
                        Align::Center,
                        [0x8a, 0x6a, 0x3c],
                        u,
                        1.0,
                    );
                    break;
                }
            }
        }
    }

    fn draw_journey(&mut self, points: &[(f32, f32)], progress: f32) {
        let u = self.unit;
        let lengths: Vec<f32> = points
            .windows(2)
            .map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1))
            .collect();
        let mut left = lengths.iter().sum::<f32>() * progress;
        let Some(&start) = points.first() else {
            return;
        };
        let mut drawn = vec![start];
        for (pair, &length) in points.windows(2).zip(&lengths) {
            if left <= 0.0 {
                break;
            }
            let f = (left / length.max(0.001)).min(1.0);
            drawn.push((
                pair[0].0 + (pair[1].0 - pair[0].0) * f,
                pair[0].1 + (pair[1].1 - pair[0].1) * f,
            ));
            left -= length;
        }
        let none = Transform::identity();
        let red = paint(RED, 1.0);
        if let Some(path) = line_through(&drawn, false) {
            self.frame
                .stroke_path(&path, &red, &pen(3.0 * u, &[9.0 * u, 7.0 * u]), none, None);
        }
        let head = drawn[drawn.len() - 1];
        for (at, r) in [(start, 4.0), (head, 6.0)] {
            if let Some(dot) = circle(at.0, at.1, r * u) {
                self.frame
                    .fill_path(&dot, &red, FillRule::Winding, none, None);
            }
        }
    }

    fn draw_marker(&mut self, data: &Data, moment: &Moment, lens: Lens) {
        let alpha = moment.marker;
        let Some(place) = data.places.get(data.events[moment.index].place()) else {
            return;
        };
        if alpha <= 0.0 {
            return;
        }
        let u = self.unit;
        let none = Transform::identity();
        let (x, y) = lens.at([place.lon, place.lat]);
        let dash: &[f32] = if place.doubt == 2 {
            &[5.0 * u, 5.0 * u]
        } else {
            &[]
        };
        let pulse = (16.0 + (moment.clock / 0.45).sin() * 2.5) * u;
        if let Some(ring) = circle(x, y, pulse) {
            self.frame
                .stroke_path(&ring, &paint(RED, alpha), &pen(2.5 * u, dash), none, None);
        }
        if let Some(dot) = circle(x, y, 5.0 * u) {
            self.frame
                .fill_path(&dot, &paint(RED, alpha), FillRule::Winding, none, None);
        }
        halo(
            &mut self.frame,
            &self.lettering,
            &place.name,
            23.0 * u,
            Face::Roman,
            (x, y - 36.0 * u),
            Align::Center,
            DARK_INK,
            u,
            alpha,
        );
        if place.doubt > 0 {
            let note = if place.doubt == 2 {
                "location debated"
            } else {
                "traditional site"
            };
            halo(
                &mut self.frame,
                &self.lettering,
                note,
                14.0 * u,
                Face::Italic,
                (x, y + 31.0 * u),
                Align::Center,
                INK,
                u,
                alpha,
            );
        }
    }

    fn wrap(&self, text: &str, size: f32, face: Face, width: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split_whitespace() {
            let last = lines.len() - 1;
            let tried = format!("{} {word}", lines[last]).trim().to_string();
            if self.lettering.width(&tried, size, face) > width && !lines[last].is_empty() {
                lines.push(word.to_string());
            } else {
                lines[last] = tried;
            }
        }
        lines
    }

    fn draw_caption(&mut self, data: &Data, moment: &Moment) {
        let alpha = moment.caption;
        if alpha <= 0.0 {
            return;
        }
        let u = self.unit;
        let event = &data.events[moment.index];
        let (w, h) = (self.frame.width() as f32, self.frame.height() as f32);
        let width = (760.0 * u).min(w - 40.0);
        let inner = width - 56.0 * u;
        let verse = data.verses.get(&event.reference);
        let body = self.wrap(&event.text, 20.0 * u, Face::Roman, inner);
        let quote = verse.map_or(vec![], |v| {
            self.wrap(
                &format!("\u{201c}{v}\u{201d}"),
                19.0 * u,
                Face::Italic,
                inner,
            )
        });
        let quoted = if quote.is_empty() {
            0.0
        } else {
            quote.len() as f32 * 27.0 + 10.0
        };
        let height = (98.0 + body.len() as f32 * 28.0 + quoted) * u;
        let (x, y) = ((w - width) / 2.0, h - height - 28.0 * u);
        let none = Transform::identity();
        if let Some(sheet) = Rect::from_xywh(x, y, width, height) {
            self.frame
                .fill_rect(sheet, &paint(PAPER, 0.95 * alpha), none, None);
        }
        for (inset, weight) in [(0.0, 2.0), (5.0 * u, 1.0)] {
            if let Some(frame) = Rect::from_xywh(
                x + inset,
                y + inset,
                width - 2.0 * inset,
                height - 2.0 * inset,
            ) {
                let path = PathBuilder::from_rect(frame);
                self.frame.stroke_path(
                    &path,
                    &paint(INK, alpha),
                    &pen(weight * u, &[]),
                    none,
                    None,
                );
            }
        }
        // Each line is given by its top, and lettering sits about four fifths of its size below.
        let mut top = y + 16.0 * u;
        let mut put = |text: &str, size: f32, face: Face, color: Rgb, top: f32| {
            let fit = (inner / self.lettering.width(text, size, face).max(1.0)).min(1.0);
            let size = size * fit;
            if let Some(path) = self
                .lettering
                .line(text, size, face, w / 2.0, top + size * 0.8)
            {
                self.frame
                    .fill_path(&path, &paint(color, alpha), FillRule::Winding, none, None);
            }
        };
        put(&event.title, 29.0 * u, Face::Roman, DARK_INK, top);
        top += 40.0 * u;
        for line in &body {
            put(line, 20.0 * u, Face::Roman, DARK_INK, top);
            top += 28.0 * u;
        }
        if !quote.is_empty() {
            top += 10.0 * u;
            for line in &quote {
                put(line, 19.0 * u, Face::Italic, DARK_INK, top);
                top += 27.0 * u;
            }
        }
        put(&event.reference, 17.0 * u, Face::Italic, RED, top + 8.0 * u);
        if verse.is_some() && !data.notice.is_empty() {
            put(&data.notice, 11.0 * u, Face::Roman, DARK_INK, h - 18.0 * u);
        }
    }

    fn draw_counter(&mut self, data: &Data, index: usize) {
        let u = self.unit;
        let book = data.events[index].book();
        let in_book = data.events.iter().filter(|e| e.book() == book).count();
        let number = data.events[..=index]
            .iter()
            .filter(|e| e.book() == book)
            .count();
        let text = format!("{book}  {number} of {in_book}");
        let at = (self.frame.width() as f32 - 20.0 * u, 24.0 * u);
        halo(
            &mut self.frame,
            &self.lettering,
            &text,
            14.0 * u,
            Face::Roman,
            at,
            Align::Right,
            INK,
            u,
            1.0,
        );
    }
}

/// Gives the bare land the grain of paper.
fn speckle(target: &mut Pixmap, tile: &Pixmap) {
    let width = target.width() as usize;
    let plain = [LAND[0], LAND[1], LAND[2], 255];
    let tile = tile.data();
    for (y, row) in target.data_mut().chunks_exact_mut(width * 4).enumerate() {
        let from = &tile[(y % 256) * 256 * 4..][..256 * 4];
        for (x, pixel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            if *pixel == plain {
                pixel.copy_from_slice(&from[(x % 256) * 4..][..4]);
            }
        }
    }
}

/// A line of text whose middle is level with `y`.
#[allow(clippy::too_many_arguments)]
fn write(
    target: &mut Pixmap,
    lettering: &Type,
    text: &str,
    size: f32,
    face: Face,
    (x, y): (f32, f32),
    align: Align,
    color: &Paint,
) {
    let x = aligned(lettering, text, size, face, x, align);
    if let Some(path) = lettering.line(text, size, face, x, y + size * 0.32) {
        target.fill_path(&path, color, FillRule::Winding, Transform::identity(), None);
    }
}

fn aligned(lettering: &Type, text: &str, size: f32, face: Face, x: f32, align: Align) -> f32 {
    let half = lettering.width(text, size, face) / 2.0;
    match align {
        Align::Left => x + half,
        Align::Center => x,
        Align::Right => x - half,
    }
}

/// Text with a pale edge, so that it reads over anything.
#[allow(clippy::too_many_arguments)]
fn halo(
    target: &mut Pixmap,
    lettering: &Type,
    text: &str,
    size: f32,
    face: Face,
    (x, y): (f32, f32),
    align: Align,
    color: Rgb,
    unit: f32,
    alpha: f32,
) {
    let x = aligned(lettering, text, size, face, x, align);
    if let Some(path) = lettering.line(text, size, face, x, y + size * 0.32) {
        let none = Transform::identity();
        target.stroke_path(
            &path,
            &paint([226, 208, 162], 0.9 * alpha),
            &pen(4.0 * unit, &[]),
            none,
            None,
        );
        target.fill_path(&path, &paint(color, alpha), FillRule::Winding, none, None);
    }
}

/// Widely spaced capitals, centred.
fn spaced(
    target: &mut Pixmap,
    lettering: &Type,
    text: &str,
    size: f32,
    gap: f32,
    (x, y): (f32, f32),
    color: &Paint,
) {
    let letters: Vec<String> = text.chars().map(String::from).collect();
    let widths: Vec<f32> = letters
        .iter()
        .map(|c| lettering.width(c, size, Face::Roman) + gap)
        .collect();
    let mut left = x - widths.iter().sum::<f32>() / 2.0;
    for (letter, width) in letters.iter().zip(widths) {
        write(
            target,
            lettering,
            letter,
            size,
            Face::Roman,
            (left, y),
            Align::Left,
            color,
        );
        left += width;
    }
}

/// A small picture of a landmark, `r` pixels from its middle to its side.
fn glyph(target: &mut Pixmap, kind: &str, x: f32, y: f32, r: f32, unit: f32) {
    const BROWN: Rgb = [0x5c, 0x40, 0x22];
    const STONE: Rgb = [0xc4, 0xa4, 0x6c];
    let none = Transform::identity();
    let stroke = pen(1.4 * unit, &[]);
    let mut shape = |points: &[(f32, f32)], fill: Option<Rgb>, line: Rgb| {
        let points: Vec<_> = points
            .iter()
            .map(|&(a, b)| (x + a * r, y + b * r))
            .collect();
        if let Some(path) = line_through(&points, fill.is_some()) {
            if let Some(fill) = fill {
                target.fill_path(&path, &paint(fill, 1.0), FillRule::Winding, none, None);
            }
            target.stroke_path(&path, &paint(line, 1.0), &stroke, none, None);
        }
    };
    /// A circle, drawn as many short sides.
    fn round(a: f32, b: f32, c: f32) -> Vec<(f32, f32)> {
        (0..16)
            .map(|i| {
                let turn = i as f32 / 16.0 * std::f32::consts::TAU;
                (a + c * turn.cos(), b + c * turn.sin())
            })
            .collect()
    }
    match kind {
        "peak" => {
            shape(&[(-1.3, 0.6), (0.0, -1.1), (1.3, 0.6)], Some(STONE), BROWN);
            shape(
                &[(0.0, -1.1), (1.3, 0.6), (0.2, 0.6)],
                Some([0x6e, 0x50, 0x30]),
                BROWN,
            );
        }
        "pyramids" => {
            for (dx, k) in [(-1.3, 0.7), (1.2, 0.55), (0.0, 1.0)] {
                shape(
                    &[(dx - k, 0.6), (dx, 0.6 - 1.6 * k), (dx + k, 0.6)],
                    Some(STONE),
                    BROWN,
                );
                shape(&[(dx, 0.6 - 1.6 * k), (dx + 0.25 * k, 0.6)], None, BROWN);
            }
        }
        "ziggurat" => shape(
            &[
                (-1.2, 0.6),
                (-1.2, 0.1),
                (-0.8, 0.1),
                (-0.8, -0.4),
                (-0.4, -0.4),
                (-0.4, -0.9),
                (0.4, -0.9),
                (0.4, -0.4),
                (0.8, -0.4),
                (0.8, 0.1),
                (1.2, 0.1),
                (1.2, 0.6),
            ],
            Some(STONE),
            BROWN,
        ),
        "city" => shape(
            &[
                (-1.0, 0.6),
                (-1.0, -0.7),
                (-0.65, -0.7),
                (-0.65, -0.35),
                (-0.3, -0.35),
                (-0.3, -1.0),
                (0.3, -1.0),
                (0.3, -0.35),
                (0.65, -0.35),
                (0.65, -0.7),
                (1.0, -0.7),
                (1.0, 0.6),
            ],
            Some(STONE),
            BROWN,
        ),
        "palms" => {
            const LEAF: Rgb = [0x4f, 0x6b, 0x39];
            for (dx, h) in [(-0.6, 1.0), (0.6, 0.75)] {
                let top = (dx + 0.15, -h + 0.3);
                shape(&[(dx, 0.7), top], None, BROWN);
                for (a, b) in [(-0.7, 0.15), (-0.45, -0.4), (0.45, -0.4), (0.7, 0.15)] {
                    let bend = (dx + a / 2.0, -h + b - 0.1);
                    shape(&[top, bend, (dx + a, -h + 0.3 + b)], None, LEAF);
                }
            }
            shape(&[(-1.2, 0.8), (1.2, 0.8)], None, BROWN);
        }
        "cedar" => {
            shape(&[(0.0, 0.3), (0.0, 0.8)], None, BROWN);
            shape(
                &[
                    (0.0, -1.2),
                    (0.55, -0.4),
                    (0.25, -0.4),
                    (0.9, 0.3),
                    (-0.9, 0.3),
                    (-0.25, -0.4),
                    (-0.55, -0.4),
                ],
                Some([0x6f, 0x84, 0x50]),
                BROWN,
            );
        }
        "oak" => {
            shape(&[(0.0, 0.0), (0.0, 0.8)], None, BROWN);
            for (a, b) in [(-0.5, -0.2), (0.5, -0.2), (0.0, -0.7)] {
                shape(&round(a, b, 0.55), Some([0x7d, 0x8f, 0x55]), BROWN);
            }
        }
        "well" => {
            shape(&round(0.0, 0.1, 0.6), Some(STONE), BROWN);
            shape(&round(0.0, 0.1, 0.25), Some(RIVER), BROWN);
        }
        _ => {}
    }
}
