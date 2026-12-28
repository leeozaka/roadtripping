use crate::domain::{SavedPlace, Stop, day, local_time, url_query};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    pub latitude: f64,
    pub longitude: f64,
}

impl Pin {
    pub fn parse(latitude: &str, longitude: &str) -> Result<Option<Self>, &'static str> {
        if latitude.trim().is_empty() && longitude.trim().is_empty() {
            return Ok(None);
        }
        let error = "Enter latitude and longitude within the Brazil map bounds.";
        let parse = |value: &str| {
            value
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .map_err(|_| error)
        };
        let latitude = parse(latitude)?;
        let longitude = parse(longitude)?;
        if !(-34.0..=6.0).contains(&latitude) || !(-74.0..=-28.0).contains(&longitude) {
            return Err(error);
        }
        Ok(Some(Self {
            latitude,
            longitude,
        }))
    }

    fn coordinates(self) -> [f64; 2] {
        [self.longitude, self.latitude]
    }
}

const SAO_PAULO: Pin = Pin {
    latitude: -23.5505,
    longitude: -46.6333,
};
const PARATY: Pin = Pin {
    latitude: -23.2198,
    longitude: -44.7131,
};
const JABAQUARA: Pin = Pin {
    latitude: -23.2067,
    longitude: -44.7190,
};
const ORATORIO: Pin = Pin {
    latitude: -23.3410,
    longitude: -44.6470,
};

pub fn pin(stop: &Stop) -> Option<Pin> {
    stop.pin.or(match stop.place.as_str() {
        "São Paulo, SP" => Some(SAO_PAULO),
        "Centro Histórico, Paraty, RJ" => Some(PARATY),
        "Jabaquara, Paraty, RJ" => Some(JABAQUARA),
        "Vila Oratório, Paraty, RJ" => Some(ORATORIO),
        _ => None,
    })
}

pub fn navigation(stop: &Stop) -> String {
    directions(&stop.place, pin(stop))
}

pub fn directions(address: &str, pin: Option<Pin>) -> String {
    let destination = match pin {
        Some(pin) => format!("{},{}", pin.latitude, pin.longitude),
        None => address.to_owned(),
    };
    format!(
        "https://www.google.com/maps/dir/?api=1&travelmode=driving&destination={}",
        url_query(&destination)
    )
}

#[derive(Deserialize)]
struct SampleLeg {
    meters: u32,
    points: Vec<[f64; 2]>,
}

#[derive(Deserialize)]
struct SampleRoutes {
    sao_paulo_paraty: SampleLeg,
    paraty_jabaquara: SampleLeg,
}

fn sample_leg(from: Pin, to: Pin) -> Option<(u32, Vec<[f64; 2]>)> {
    static ROUTES: std::sync::OnceLock<SampleRoutes> = std::sync::OnceLock::new();
    let routes = ROUTES.get_or_init(|| {
        serde_json::from_str(include_str!("../data/costa-verde-routes.json"))
            .expect("bundled route fixture must be valid")
    });
    let (first, leg) = match (from, to) {
        (SAO_PAULO, PARATY) | (PARATY, SAO_PAULO) => (SAO_PAULO, &routes.sao_paulo_paraty),
        (PARATY, JABAQUARA) | (JABAQUARA, PARATY) => (PARATY, &routes.paraty_jabaquara),
        _ if from == to => return Some((0, vec![])),
        _ => return None,
    };
    let mut points = leg.points.clone();
    if from != first {
        points.reverse();
    }
    Some((leg.meters, points))
}

fn collection(features: Vec<Value>) -> Value {
    json!({"type":"FeatureCollection","features":features})
}

pub fn view(stops: &[Stop], saved_hotel: Option<&SavedPlace>, now: DateTime<Utc>) -> Value {
    let mut scheduled: Vec<_> = stops
        .iter()
        .enumerate()
        .filter_map(|(id, stop)| stop.start.map(|start| (start, id, stop)))
        .collect();
    scheduled.sort_by_key(|(start, id, _)| (*start, *id));
    let describe = |id, stop: &Stop, start: DateTime<Utc>| {
        json!({
            "id":id,"title":stop.title,"place":stop.place,"tag":stop.tag,
            "local":local_time(stop,start),"navigation":navigation(stop),"pin":pin(stop),
            "return_to_hotel":stop.return_to_hotel,"saved_place_name":stop.saved_place_name
        })
    };
    let next = scheduled
        .iter()
        .find(|(start, _, _)| *start >= now)
        .map(|&(start, id, stop)| describe(id, stop, start));
    let mut days = BTreeMap::<String, Vec<_>>::new();
    for (start, id, stop) in scheduled {
        days.entry(day(stop, start))
            .or_default()
            .push((start, id, stop));
    }

    let mut overview = Vec::new();
    let mut routes = BTreeMap::new();
    for (day, stops) in days {
        let mut features = Vec::new();
        let mut sample_meters = 0;
        let mut missing_legs = 0;
        let mut previous = None;
        let hotel = match saved_hotel {
            Some(place) => Some((place.title.as_str(), place.address.as_str(), place.pin)),
            None => stops
                .iter()
                .find(|(_, _, stop)| stop.tag == "Stay")
                .map(|(_, _, stop)| (stop.title.as_str(), stop.place.as_str(), pin(stop))),
        };
        let hotel_pin = hotel.and_then(|(_, _, pin)| pin);
        let uses_hotel = stops.iter().any(|(_, _, stop)| stop.return_to_hotel);
        let mut add_leg = |from: Option<Pin>, to: Option<Pin>| match from
            .zip(to)
            .and_then(|(from, to)| sample_leg(from, to))
        {
            Some((meters, points)) => {
                sample_meters += meters;
                if !points.is_empty() {
                    features.push(json!({"type":"Feature", "properties":{},
                            "geometry":{"type":"LineString","coordinates":points}}));
                }
            }
            None => missing_legs += 1,
        };
        for (_, _, stop) in &stops {
            let current = pin(stop);
            if let Some(previous) = previous {
                add_leg(previous, current);
            }
            previous = Some(current);
            if stop.return_to_hotel {
                add_leg(current, hotel_pin);
                previous = Some(hotel_pin);
            }
        }

        let entries: Vec<_> = stops
            .iter()
            .map(|&(start, id, stop)| {
                let item = describe(id, stop, start);
                if let Some(point) = pin(stop) {
                    features.push(json!({"type":"Feature","properties": item,
                    "geometry":{"type":"Point","coordinates":point.coordinates()}}));
                }
                item
            })
            .collect();
        let return_place = hotel.filter(|_| uses_hotel).map(|(title, address, point)| {
            let directions = directions(address, point);
            if let Some(point) = point
                && !stops.iter().any(|(_, _, stop)| pin(stop) == Some(point))
            {
                features.push(json!({"type":"Feature","properties":{"title":title,"place":address,"tag":"Stay"},
                    "geometry":{"type":"Point","coordinates":point.coordinates()}}));
            }
            json!({"title":title,"address":address,"navigation":directions})
        });
        overview.extend(features.iter().cloned());
        routes.insert(
            day,
            json!({"stops":entries,"sample_km":(f64::from(sample_meters) / 100.0).round() / 10.0,
            "missing_legs":missing_legs,"return_place":return_place,"map":collection(features)}),
        );
    }
    json!({"next":next,"days":routes,"overview":collection(overview)})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::sample;

    #[test]
    fn sample_routes_stay_within_each_local_day_and_list_next_stop() {
        let trip = sample();
        let now = "2027-02-19T12:00:00Z".parse().unwrap();
        let result = view(&trip.stops, None, now);
        assert_eq!(result["next"]["title"], "Coffee in Paraty");
        assert_eq!(result["days"]["2027-02-19"]["sample_km"], 271.8);
        assert_eq!(result["days"]["2027-02-20"]["sample_km"], 0.0);
        assert_eq!(result["overview"]["features"].as_array().unwrap().len(), 6);
    }

    #[test]
    fn unknown_legs_are_reported_and_hotel_returns_are_included() {
        let mut trip = sample();
        trip.stops[1].return_to_hotel = true;
        let now = Utc::now();
        assert_eq!(
            view(&trip.stops, None, now)["days"]["2027-02-19"]["sample_km"],
            271.8
        );
        trip.stops[1].pin = Pin::parse("-23.2", "-44.7").unwrap();
        let result = view(&trip.stops, None, now);
        assert_eq!(result["days"]["2027-02-19"]["missing_legs"], 2);
        assert_eq!(result["days"]["2027-02-19"]["sample_km"], 0.0);
        assert!(Pin::parse("NaN", "-44").is_err());
        assert!(Pin::parse("-23", "").is_err());
    }
}
