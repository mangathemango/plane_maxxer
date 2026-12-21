use plane_maxxer::telemetery::readsb::ReadsbFeed;
use serde_json::Value;
use std::fmt::Display;
use std::fs;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

const DEFAULT_PATH: &str = "/run/readsb/aircraft.json";
const REFRESH_INTERVAL: Duration = Duration::from_secs(2);

fn main() {
    let path = &DEFAULT_PATH.to_owned();

    loop {
        print!("\x1b[2J\x1b[H");
        println!("  PLANE MAXXER  |  local air traffic");
        println!("  Data: {path}");
        println!();

        match fs::read_to_string(path) {
            Ok(contents) => match serde_json::from_str::<ReadsbFeed>(&contents) {
                Ok(feed) => render_aircrafts(&feed),
                Err(error) => println!("  Waiting for valid aircraft data: {error}"),
            },
            Err(error) => println!("  Waiting for readsb data: {error}"),
        }

        println!();
        println!("  Refreshes every 2 seconds. Press Ctrl-C to quit.");
        let _ = io::stdout().flush();
        thread::sleep(REFRESH_INTERVAL);
    }
}

fn render_aircrafts(feed: &ReadsbFeed) {
    if feed.aircraft.is_empty() {
        println!("  No aircraft detected. The sky is having a quiet day.");
        return;
    }

    println!("  {} aircraft detected\n", feed.aircraft.len());
    for (index, plane) in feed.aircraft.iter().enumerate() {
        let hex = &plane.hex;
        let callsign = plane.flight.clone().unwrap_or("no callsign".into());
        let altitude: String = if let Some(alt_baro) = &plane.alt_baro {
            alt_baro.to_string()
        } else if let Some(alt_geom) = plane.alt_geom {
            alt_geom.to_string()
        } else {
            "unknown".to_string()
        };
        let speed = plane.gs.map_or("unknown".to_string(), |gs| gs.to_string());
        let heading = plane
            .track
            .map_or("unknown".to_string(), |track| track.to_string());
        let squawk = plane.squawk.clone().unwrap_or("unknown".to_string());

        println!("  {:02}. {}  ({})", index + 1, callsign, hex);
        println!(
            "      Altitude: {altitude} ft   Speed: {speed} kt   Heading: {heading} deg    Squawk: {squawk}"
        );
        println!();
    }
}
