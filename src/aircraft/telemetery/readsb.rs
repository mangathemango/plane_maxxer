use serde::Deserialize;
use serde_json::Value;

use crate::aircraft::aircraft::{
    AircraftTelemetery, AircraftType, Altitude, Emergency, NavMode, SilType,
};

#[derive(Debug, Deserialize)]
pub struct ReadsbFeed {
    pub now: f64,
    pub messages: u64,
    pub aircraft: Vec<ReadsbAircraft>,
}

/// Refer to https://github.com/wiedehopf/readsb/blob/dev/README-json.md
#[derive(Debug, Deserialize)]
pub struct ReadsbAircraft {
    /// Aircraft address as 6 hexadecimal digits; non-ICAO addresses may start with `~`.
    pub hex: String,
    /// Message/source type, such as `adsb_icao`, `mlat`, or `mode_s`.
    #[serde(rename = "type")]
    pub aircraft_type: Option<String>,
    /// Callsign or registration, up to 8 characters.
    pub flight: Option<String>,

    /// Raw barometric altitude value: feet as a number or `ground` as a string.
    pub alt_baro: Option<Value>,
    /// Geometric (GNSS/INS) altitude in feet.
    pub alt_geom: Option<f64>,

    /// Ground speed in knots.
    pub gs: Option<f64>,
    /// Indicated airspeed in knots.
    pub ias: Option<f64>,
    /// True airspeed in knots.
    pub tas: Option<f64>,
    /// Mach number.
    pub mach: Option<f64>,
    /// True track over ground in degrees (0–359).
    pub track: Option<f64>,
    /// Rate of change of track in degrees per second.
    pub track_rate: Option<f64>,
    /// Roll angle in degrees; negative values indicate a left roll.
    pub roll: Option<f64>,
    /// Heading clockwise from magnetic north, in degrees.
    pub mag_heading: Option<f64>,
    /// Heading clockwise from true north, in degrees.
    pub true_heading: Option<f64>,
    /// Barometric vertical rate in feet per minute.
    pub baro_rate: Option<f64>,
    /// Geometric vertical rate in feet per minute.
    pub geom_rate: Option<f64>,
    /// Mode A transponder code (squawk), as four octal digits.
    pub squawk: Option<String>,
    /// ADS-B emergency/priority status, such as `general`, `lifeguard`, or `nordo`.
    pub emergency: Option<String>,
    /// Emitter category identifying the aircraft or vehicle class.
    pub category: Option<String>,
    /// Altimeter setting in hPa.
    pub nav_qnh: Option<f64>,
    /// Selected altitude from the Mode Control Panel / Flight Control Unit, in feet.
    pub nav_altitude_mcp: Option<f64>,
    /// Selected altitude from the Flight Management System, in feet.
    pub nav_altitude_fms: Option<f64>,
    /// Selected heading in degrees; true or magnetic reference is not specified.
    pub nav_heading: Option<f64>,
    /// Currently engaged automation modes, such as `autopilot`, `lnav`, or `tcas`.
    pub nav_modes: Option<Vec<String>>,
    /// Latitude in decimal degrees.
    pub lat: Option<f64>,
    /// Longitude in decimal degrees.
    pub lon: Option<f64>,
    /// Navigation Integrity Category for position.
    pub nic: Option<u8>,
    /// Position radius of containment in meters.
    pub rc: Option<f64>,
    /// Seconds since the position was last updated.
    pub seen_pos: Option<f64>,
    /// ADS-B version number.
    pub version: Option<u8>,
    /// Navigation Integrity Category for barometric altitude.
    pub nic_baro: Option<u8>,
    /// Navigation Accuracy Category for position.
    pub nac_p: Option<u8>,
    /// Navigation Accuracy Category for velocity.
    pub nac_v: Option<u8>,
    /// Source Integrity Level.
    pub sil: Option<u8>,
    /// How SIL is interpreted: `unknown`, `perhour`, or `persample`.
    pub sil_type: Option<String>,
    /// Geometric Vertical Accuracy.
    pub gva: Option<u8>,
    /// System Design Assurance.
    pub sda: Option<u8>,
    /// Names of fields derived from MLAT data.
    pub mlat: Option<Vec<String>>,
    /// Names of fields derived from TIS-B data.
    pub tisb: Option<Vec<String>>,
    /// Mode S messages received from this aircraft.
    pub messages: Option<u64>,
    /// Seconds since any message was received from this aircraft.
    pub seen: Option<f64>,
    /// Recent average signal power in dBFS; values are negative.
    pub rssi: Option<f64>,
    /// Flight status alert bit.
    pub alert: Option<u8>,
    /// Special Position Identification (SPI) bit.
    pub spi: Option<u8>,
    /// Calculated wind direction in degrees.
    pub wd: Option<f64>,
    /// Calculated wind speed in knots.
    pub ws: Option<f64>,
    /// Calculated outer/static air temperature in Celsius.
    pub oat: Option<f64>,
    /// Calculated total air temperature in Celsius.
    pub tat: Option<f64>,
    /// Experimental ACAS resolution-advisory data; format may change.
    pub acas_ra: Option<serde_json::Value>,
    /// Experimental Unix timestamp before which GPS was last known to be reliable.
    #[serde(rename = "gpsOkBefore")]
    pub gps_ok_before: Option<f64>,
}

impl From<ReadsbAircraft> for AircraftTelemetery {
    fn from(aircraft: ReadsbAircraft) -> Self {
        Self {
            hex: aircraft.hex,
            aircraft_type: aircraft.aircraft_type.map(AircraftType::from),
            flight: aircraft.flight,
            alt_baro: aircraft.alt_baro.map(parse_altitude),
            alt_geom: aircraft.alt_geom,
            gs: aircraft.gs,
            ias: aircraft.ias,
            tas: aircraft.tas,
            mach: aircraft.mach,
            track: aircraft.track,
            track_rate: aircraft.track_rate,
            roll: aircraft.roll,
            mag_heading: aircraft.mag_heading,
            true_heading: aircraft.true_heading,
            baro_rate: aircraft.baro_rate,
            geom_rate: aircraft.geom_rate,
            squawk: aircraft.squawk,
            emergency: aircraft.emergency.map(Emergency::from),
            category: aircraft.category,
            nav_qnh: aircraft.nav_qnh,
            nav_altitude_mcp: aircraft.nav_altitude_mcp,
            nav_altitude_fms: aircraft.nav_altitude_fms,
            nav_heading: aircraft.nav_heading,
            nav_modes: aircraft
                .nav_modes
                .map(|modes| modes.into_iter().map(NavMode::from).collect()),
            lat: aircraft.lat,
            lon: aircraft.lon,
            nic: aircraft.nic,
            rc: aircraft.rc,
            seen_pos: aircraft.seen_pos,
            version: aircraft.version,
            nic_baro: aircraft.nic_baro,
            nac_p: aircraft.nac_p,
            nac_v: aircraft.nac_v,
            sil: aircraft.sil,
            sil_type: aircraft.sil_type.map(SilType::from),
            gva: aircraft.gva,
            sda: aircraft.sda,
            mlat: aircraft.mlat,
            tisb: aircraft.tisb,
            messages: aircraft.messages,
            seen: aircraft.seen,
            rssi: aircraft.rssi,
            alert: aircraft.alert.map(|value| value != 0),
            spi: aircraft.spi.map(|value| value != 0),
            wd: aircraft.wd,
            ws: aircraft.ws,
            oat: aircraft.oat,
            tat: aircraft.tat,
            acas_ra: aircraft.acas_ra,
            gps_ok_before: aircraft.gps_ok_before,
        }
    }
}

fn parse_altitude(value: Value) -> Altitude {
    match value {
        Value::Number(number) => number
            .as_f64()
            .map(Altitude::Feet)
            .unwrap_or_else(|| Altitude::Other(Value::Number(number))),
        Value::String(value) if value == "ground" => Altitude::Ground,
        other => Altitude::Other(other),
    }
}

#[cfg(test)]
mod tests {
    use super::ReadsbAircraft;

    #[test]
    fn deserializes_readsb_aircraft_as_raw_values() {
        let aircraft: ReadsbAircraft = serde_json::from_str(
            r#"{"hex":"abc123","type":"adsb_icao","alt_baro":"ground","nav_modes":["autopilot"],"gpsOkBefore":123.5}"#,
        )
        .unwrap();

        assert_eq!(aircraft.aircraft_type.as_deref(), Some("adsb_icao"));
        assert_eq!(aircraft.alt_baro, Some(serde_json::json!("ground")));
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

        assert_eq!(aircraft.alt_baro, Some(serde_json::json!(12000)));
    }
}
