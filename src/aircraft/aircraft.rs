/// Distance measured in feet.
pub type Feet = f64;
/// Speed measured in knots.
pub type Knots = f64;
/// Mach ratio.
pub type MachNumber = f64;
/// Angle measured in degrees.
pub type Degrees = f64;
/// Angular rate measured in degrees per second.
pub type DegreesPerSecond = f64;
/// Vertical speed measured in feet per minute.
pub type FeetPerMinute = f64;
/// Pressure measured in hectopascals.
pub type Hectopascals = f64;
/// Latitude measured in decimal degrees.
pub type Latitude = f64;
/// Longitude measured in decimal degrees.
pub type Longitude = f64;
/// Distance measured in meters.
pub type Meters = f64;
/// Duration measured in seconds.
pub type Seconds = f64;
/// Signal power measured in dBFS.
pub type DecibelsFullScale = f64;
/// Temperature measured in degrees Celsius.
pub type Celsius = f64;
/// Unix timestamp measured in seconds since the epoch.
pub type UnixTimestamp = f64;

#[derive(Debug, Clone, PartialEq)]
pub struct AircraftTelemetery {
    pub hex: String,
    pub aircraft_type: Option<AircraftType>,
    pub flight: Option<String>,

    pub alt_baro: Option<Altitude>,
    pub alt_geom: Option<Feet>,

    pub gs: Option<Knots>,
    pub ias: Option<Knots>,
    pub tas: Option<Knots>,
    pub mach: Option<MachNumber>,
    pub track: Option<Degrees>,
    pub track_rate: Option<DegreesPerSecond>,
    pub roll: Option<Degrees>,
    pub mag_heading: Option<Degrees>,
    pub true_heading: Option<Degrees>,
    pub baro_rate: Option<FeetPerMinute>,
    pub geom_rate: Option<FeetPerMinute>,
    pub squawk: Option<String>,
    pub emergency: Option<Emergency>,
    pub category: Option<String>,
    pub nav_qnh: Option<Hectopascals>,
    pub nav_altitude_mcp: Option<Feet>,
    pub nav_altitude_fms: Option<Feet>,
    pub nav_heading: Option<Degrees>,
    pub nav_modes: Option<Vec<NavMode>>,
    pub lat: Option<Latitude>,
    pub lon: Option<Longitude>,
    pub nic: Option<u8>,
    pub rc: Option<Meters>,
    pub seen_pos: Option<Seconds>,
    pub version: Option<u8>,
    pub nic_baro: Option<u8>,
    pub nac_p: Option<u8>,
    pub nac_v: Option<u8>,
    pub sil: Option<u8>,
    pub sil_type: Option<SilType>,
    pub gva: Option<u8>,
    pub sda: Option<u8>,
    pub mlat: Option<Vec<String>>,
    pub tisb: Option<Vec<String>>,
    pub messages: Option<u64>,
    pub seen: Option<Seconds>,
    pub rssi: Option<DecibelsFullScale>,
    pub alert: Option<bool>,
    pub spi: Option<bool>,
    pub wd: Option<Degrees>,
    pub ws: Option<Knots>,
    pub oat: Option<Celsius>,
    pub tat: Option<Celsius>,
    pub acas_ra: Option<serde_json::Value>,
    pub gps_ok_before: Option<UnixTimestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AircraftType {
    AdsbIcao,
    AdsbIcaoNt,
    AdsrIcao,
    TisbIcao,
    Adsc,
    Mlat,
    OtherSource,
    ModeS,
    AdsbOther,
    AdsrOther,
    TisbOther,
    TisbTrackfile,
    Other(String),
}

impl From<String> for AircraftType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "adsb_icao" => Self::AdsbIcao,
            "adsb_icao_nt" => Self::AdsbIcaoNt,
            "adsr_icao" => Self::AdsrIcao,
            "tisb_icao" => Self::TisbIcao,
            "adsc" => Self::Adsc,
            "mlat" => Self::Mlat,
            "other" => Self::OtherSource,
            "mode_s" => Self::ModeS,
            "adsb_other" => Self::AdsbOther,
            "adsr_other" => Self::AdsrOther,
            "tisb_other" => Self::TisbOther,
            "tisb_trackfile" => Self::TisbTrackfile,
            _ => Self::Other(value),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Altitude {
    Feet(Feet),
    Ground,
    Other(serde_json::Value),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Emergency {
    None,
    General,
    Lifeguard,
    MinFuel,
    NoRadio,
    Unlawful,
    Downed,
    Reserved,
    Other(String),
}

impl From<String> for Emergency {
    fn from(value: String) -> Self {
        match value.as_str() {
            "none" => Self::None,
            "general" => Self::General,
            "lifeguard" => Self::Lifeguard,
            "minfuel" => Self::MinFuel,
            "nordo" => Self::NoRadio,
            "unlawful" => Self::Unlawful,
            "downed" => Self::Downed,
            "reserved" => Self::Reserved,
            _ => Self::Other(value),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NavMode {
    Autopilot,
    Vnav,
    AltHold,
    Approach,
    Lnav,
    Tcas,
    Other(String),
}

impl From<String> for NavMode {
    fn from(value: String) -> Self {
        match value.as_str() {
            "autopilot" => Self::Autopilot,
            "vnav" => Self::Vnav,
            "althold" => Self::AltHold,
            "approach" => Self::Approach,
            "lnav" => Self::Lnav,
            "tcas" => Self::Tcas,
            _ => Self::Other(value),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SilType {
    Unknown,
    PerHour,
    PerSample,
    Other(String),
}

impl From<String> for SilType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "unknown" => Self::Unknown,
            "perhour" => Self::PerHour,
            "persample" => Self::PerSample,
            _ => Self::Other(value),
        }
    }
}

pub struct Aircraft {
    telemetery: Option<AircraftTelemetery>,
}

#[cfg(test)]
mod tests {
    use super::{AircraftType, Altitude, Emergency, NavMode, SilType};
    use crate::aircraft::telemetery::readsb::ReadsbAircraft;

    #[test]
    fn converts_readsb_fields_to_telemetry_types() {
        let readsb: ReadsbAircraft = serde_json::from_str(
            r#"{
                "hex":"abc123",
                "type":"adsb_icao",
                "alt_baro":"ground",
                "emergency":"nordo",
                "nav_modes":["autopilot","future_mode"],
                "sil_type":"perhour",
                "alert":1,
                "spi":0
            }"#,
        )
        .unwrap();

        let telemetry = super::AircraftTelemetery::from(readsb);

        assert_eq!(telemetry.hex, "abc123");
        assert_eq!(telemetry.aircraft_type, Some(AircraftType::AdsbIcao));
        assert_eq!(telemetry.alt_baro, Some(Altitude::Ground));
        assert_eq!(telemetry.emergency, Some(Emergency::NoRadio));
        assert_eq!(
            telemetry.nav_modes,
            Some(vec![
                NavMode::Autopilot,
                NavMode::Other("future_mode".to_string())
            ])
        );
        assert_eq!(telemetry.sil_type, Some(SilType::PerHour));
        assert_eq!(telemetry.alert, Some(true));
        assert_eq!(telemetry.spi, Some(false));
    }

    #[test]
    fn preserves_unrecognized_raw_altitude() {
        let readsb: ReadsbAircraft =
            serde_json::from_str(r#"{"hex":"abc123","alt_baro":"unexpected"}"#).unwrap();
        let telemetry = super::AircraftTelemetery::from(readsb);

        assert_eq!(
            telemetry.alt_baro,
            Some(Altitude::Other(serde_json::json!("unexpected")))
        );
    }
}
