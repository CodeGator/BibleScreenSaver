//! The events, places and geography, built into the program from the files in `data`.

use serde::Deserialize;
use std::collections::HashMap;

pub type Point = [f32; 2];

#[derive(Deserialize)]
pub struct Place {
    pub lon: f32,
    pub lat: f32,
    pub name: String,
    /// 0 is well established, 1 traditional or probable, 2 debated.
    pub doubt: u8,
}

/// A stop on a journey: a place by its key, or a bare longitude and latitude.
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Stop {
    Place(String),
    At(Point),
}

#[derive(Deserialize)]
pub struct Event {
    #[serde(rename = "ref")]
    pub reference: String,
    pub title: String,
    pub text: String,
    /// One stop is a place; more are a journey.
    pub route: Vec<Stop>,
    /// The place to mark, when it is not where the journey ends.
    pub mark: Option<String>,
    /// The width of the view in degrees, when the usual one will not do.
    pub span: Option<f32>,
    #[serde(default)]
    pub nt: bool,
}

impl Event {
    pub fn book(&self) -> &str {
        self.reference.rsplit_once(' ').map_or("", |(book, _)| book)
    }

    /// The key of the place this event is at.
    pub fn place(&self) -> &str {
        if let Some(mark) = &self.mark {
            return mark;
        }
        match self.route.last() {
            Some(Stop::Place(key)) => key,
            _ => "",
        }
    }
}

#[derive(Deserialize)]
struct Geo {
    land: Vec<Vec<Point>>,
    lakes: Vec<Vec<Point>>,
    rivers: Vec<Vec<Point>>,
}

/// Kind, longitude, latitude, name, and the widest view at which it is named.
#[derive(Deserialize)]
pub struct Landmark(pub String, pub f32, pub f32, pub String, pub f32);

#[derive(Deserialize)]
struct Scenery {
    landmarks: Vec<Landmark>,
    roads: Vec<(String, Vec<Point>)>,
    deserts: Vec<[f32; 5]>,
    hills: Vec<[f32; 5]>,
    labels: Vec<Vec<serde_json::Value>>,
    extra_rivers: Vec<Vec<Point>>,
    dead_sea: Vec<Point>,
}

/// A name written across the country.
pub struct Label {
    pub text: String,
    pub at: Point,
    /// The narrowest and widest views that show it.
    pub views: [f32; 2],
    pub nt_only: bool,
}

#[derive(Deserialize)]
struct Verses {
    notice: String,
    verses: HashMap<String, String>,
}

pub struct Data {
    pub places: HashMap<String, Place>,
    pub events: Vec<Event>,
    pub land: Vec<Vec<Point>>,
    pub lakes: Vec<Vec<Point>>,
    pub rivers: Vec<Vec<Point>>,
    pub landmarks: Vec<Landmark>,
    pub roads: Vec<(String, Vec<Point>)>,
    pub labels: Vec<Label>,
    /// Longitude, latitude and size.
    pub hills: Vec<[f32; 3]>,
    /// Longitude, latitude, and a number that picks the kind of mark.
    pub sands: Vec<[f32; 3]>,
    pub verses: HashMap<String, String>,
    pub notice: String,
}

fn read<'a, T: Deserialize<'a>>(name: &str, json: &'a str) -> Result<T, String> {
    serde_json::from_str(json).map_err(|e| format!("{name} could not be read: {e}"))
}

impl Data {
    pub fn load() -> Result<Self, String> {
        let geo: Geo = read("geo.json", include_str!("../data/geo.json"))?;
        let scenery: Scenery = read("scenery.json", include_str!("../data/scenery.json"))?;
        let verses: Verses = read("verses.json", include_str!("../data/verses.json"))?;

        // The Dead Sea has shrunk, so the modern outline is swapped for its older one.
        let mut lakes = geo.lakes;
        lakes.retain(|ring| {
            !ring
                .iter()
                .all(|&[x, y]| x > 35.2 && x < 35.8 && y > 30.7 && y < 31.95)
        });
        lakes.push(scenery.dead_sea);
        let mut rivers = geo.rivers;
        rivers.extend(scenery.extra_rivers);

        // Whether a point is on land, by counting the shores between it and the west.
        let dry = |x: f32, y: f32| {
            geo.land.iter().fold(false, |inside, ring| {
                ring.iter()
                    .enumerate()
                    .fold(inside, |inside, (i, &[bx, by])| {
                        let [ax, ay] = ring[(i + ring.len() - 1) % ring.len()];
                        let crossed =
                            (ay > y) != (by > y) && x < ax + (y - ay) / (by - ay) * (bx - ax);
                        inside ^ crossed
                    })
            })
        };
        // Hills and sand are scattered the same way every time.
        let mut seed = 7_u64;
        let mut random = move || {
            seed = seed * 16807 % 2_147_483_647;
            seed as f32 / 2_147_483_647.0
        };
        let mut hills = vec![];
        for [x, y, w, h, n] in scenery.hills {
            for _ in 0..n as usize {
                let lon = x + (random() - 0.5) * 2.0 * w;
                let lat = y + (random() - 0.5) * 2.0 * h;
                hills.push([lon, lat, 0.6 + random() * 0.7]);
            }
        }
        let mut sands = vec![];
        for [x, y, w, h, n] in scenery.deserts {
            for _ in 0..n as usize {
                let lon = x + (random() + random() - 1.0) * w;
                let lat = y + (random() + random() - 1.0) * h;
                sands.push([lon, lat, random()]);
            }
        }

        hills.retain(|&[lon, lat, _]| dry(lon, lat));
        sands.retain(|&[lon, lat, _]| dry(lon, lat));

        let labels = scenery
            .labels
            .iter()
            .filter_map(|l| {
                let number = |i: usize| l.get(i)?.as_f64().map(|v| v as f32);
                Some(Label {
                    text: l.first()?.as_str()?.to_string(),
                    at: [number(1)?, number(2)?],
                    views: [number(3)?, number(4)?],
                    nt_only: l.get(5).is_some(),
                })
            })
            .collect();

        Ok(Self {
            places: read("places.json", include_str!("../data/places.json"))?,
            events: read("events.json", include_str!("../data/events.json"))?,
            land: geo.land,
            lakes,
            rivers,
            landmarks: scenery.landmarks,
            roads: scenery.roads,
            labels,
            hills,
            sands,
            verses: verses.verses,
            notice: verses.notice,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_event_has_its_places() {
        let data = Data::load().unwrap();
        assert!(!data.events.is_empty());
        for event in &data.events {
            assert!(
                data.places.contains_key(event.place()),
                "{}",
                event.reference
            );
            for stop in &event.route {
                if let Stop::Place(key) = stop {
                    assert!(data.places.contains_key(key), "{}: {key}", event.reference);
                }
            }
        }
    }
}
