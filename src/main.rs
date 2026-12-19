use serde_json::Value;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

const DEFAULT_PATH: &str = "/run/readsb/aircraft.json";
const REFRESH_INTERVAL: Duration = Duration::from_secs(2);


fn main() {
    let mut path = DEFAULT_PATH.to_owned();
    let mut once = false;
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--once" => once = true,
            "--file" => match args.next() {
                Some(value) => path = value,
                None => {
                    eprintln!("--file requires a path");
                    std::process::exit(2);
                }
            },
            "--help" | "-h" => {
                println!("Usage: plane_maxxer [--once] [--file PATH]");
                println!("Reads readsb aircraft JSON (default: {DEFAULT_PATH})");
                return;
            }
            _ => {
                eprintln!("Unknown argument: {arg}");
                eprintln!("Run with --help for usage.");
                std::process::exit(2);
            }
        }
    }

    loop {
        render(&path);
        if once {
            break;
        }
        thread::sleep(REFRESH_INTERVAL);
    }
}

fn render(path: &str) {
    print!("\x1b[2J\x1b[H");
    println!("  PLANE MAXXER  |  local air traffic");
    println!("  Data: {path}");
    println!();

    match fs::read_to_string(path) {
        Ok(contents) => match serde_json::from_str::<Value>(&contents) {
            Ok(data) => render_aircraft(&data),
            Err(error) => println!("  Waiting for valid aircraft data: {error}"),
        },
        Err(error) => println!("  Waiting for readsb data: {error}"),
    }

    println!();
    println!("  Refreshes every 2 seconds. Press Ctrl-C to quit.");
    let _ = io::stdout().flush();
}

fn render_aircraft(data: &Value) {
    let aircraft = data.get("aircraft").and_then(Value::as_array);

    let Some(aircraft) = aircraft else {
        println!("  No aircraft list found in this JSON.");
        return;
    };

    if aircraft.is_empty() {
        println!("  No aircraft detected. The sky is having a quiet day.");
        return;
    }

    println!("  {} aircraft detected\n", aircraft.len());
    for (index, plane) in aircraft.iter().enumerate() {
        let hex = display_value(plane.get("hex")).unwrap_or_else(|| "unknown".to_owned());
        let callsign = display_value(plane.get("flight"))
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "no callsign".to_owned());
        let altitude = display_value(plane.get("alt_baro"))
            .or_else(|| display_value(plane.get("alt_geom")))
            .unwrap_or_else(|| "unknown".to_owned());
        let speed = display_value(plane.get("gs")).unwrap_or_else(|| "unknown".to_owned());
        let heading = display_value(plane.get("track")).unwrap_or_else(|| "unknown".to_owned());
        let squawk = display_value(plane.get("squawk")).unwrap_or_else(|| "----".to_owned());

        println!("  {:02}. {}  ({})", index + 1, callsign, hex);
        println!("      Altitude: {altitude} ft   Speed: {speed} kt   Heading: {heading} deg");
        println!("      Squawk: {squawk}");
        println!();
    }
}

fn display_value(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) if !text.trim().is_empty() => Some(text.trim().to_owned()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}