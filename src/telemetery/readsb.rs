use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ReadsbFeed {
    pub now: f64,
    pub messages: u64,
    pub aircraft: Vec<ReadsbAircraft>,
}

/// Refer to https://github.com/wiedehopf/readsb/blob/dev/README-json.md
#[derive(Debug, Deserialize)]
pub struct ReadsbAircraft {
    pub hex: String,
    #[serde(rename = "type")]
    pub aircraft_type: Option<String>,
    pub flight: Option<String>,

    pub alt_baro: Option<Altitude>,
    pub alt_geom: Option<f64>,

    pub gs: Option<f64>,
    pub ias: Option<f64>,
    pub tas: Option<f64>,
    pub mach: Option<f64>,
    pub track: Option<f64>,
    pub track_rate: Option<f64>,
    pub roll: Option<f64>,
    pub mag_heading: Option<f64>,
    pub true_heading: Option<f64>,
    pub baro_rate: Option<f64>,
    pub geom_rate: Option<f64>,
    pub squawk: Option<String>,
    pub emergency: Option<String>,
    pub category: Option<String>,
    pub nav_qnh: Option<f64>,
    pub nav_altitude_mcp: Option<f64>,
    pub nav_altitude_fms: Option<f64>,
    pub nav_heading: Option<f64>,
    pub nav_modes: Option<Vec<String>>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub nic: Option<u8>,
    pub rc: Option<f64>,
    pub seen_pos: Option<f64>,
    pub version: Option<u8>,
    pub nic_baro: Option<u8>,
    pub nac_p: Option<u8>,
    pub nac_v: Option<u8>,
    pub sil: Option<u8>,
    pub sil_type: Option<String>,
    pub gva: Option<u8>,
    pub sda: Option<u8>,
    pub mlat: Option<Vec<String>>,
    pub tisb: Option<Vec<String>>,
    pub messages: Option<u64>,
    pub seen: Option<f64>,
    pub rssi: Option<f64>,
    pub alert: Option<bool>,
    pub spi: Option<bool>,
    pub wd: Option<f64>,
    pub ws: Option<f64>,
    pub oat: Option<f64>,
    pub tat: Option<f64>,
    pub acas_ra: Option<serde_json::Value>,
    #[serde(rename = "gpsOkBefore")]
    pub gps_ok_before: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Altitude {
    Feet(f64),
    Ground(String),
}

impl std::fmt::Display for Altitude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Altitude::Feet(ft) => write!(f, "{ft} ft"),
            Altitude::Ground(_) => write!(f, "Ground"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Altitude, ReadsbAircraft};

    #[test]
    fn deserializes_documented_aircraft_values() {
        let aircraft: ReadsbAircraft = serde_json::from_str(
            r#"{"hex":"abc123","type":"adsb_icao","alt_baro":"ground","nav_modes":["autopilot"],"gpsOkBefore":123.5}"#,
        )
        .unwrap();

        assert_eq!(aircraft.aircraft_type.as_deref(), Some("adsb_icao"));
        assert!(
            matches!(aircraft.alt_baro, Some(Altitude::Ground(ref value)) if value == "ground")
        );
        assert_eq!(
            aircraft.nav_modes.as_deref(),
            Some(&["autopilot".to_string()][..])
        );
        assert_eq!(aircraft.gps_ok_before, Some(123.5));
    }

    #[test]
    fn deserializes_numeric_baro_altitude() {
        let aircraft: ReadsbAircraft =
            serde_json::from_str(r#"{"hex":"abc123","alt_baro":12000}"#).unwrap();

        assert!(matches!(aircraft.alt_baro, Some(Altitude::Feet(12000.0))));
    }
}
