#[derive(Debug, Clone, PartialEq)]
pub struct AircraftTelemetery {
    pub hex: String,
    pub aircraft_type: Option<AircraftType>,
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
    pub emergency: Option<Emergency>,
    pub category: Option<String>,
    pub nav_qnh: Option<f64>,
    pub nav_altitude_mcp: Option<f64>,
    pub nav_altitude_fms: Option<f64>,
    pub nav_heading: Option<f64>,
    pub nav_modes: Option<Vec<NavMode>>,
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
    pub sil_type: Option<SilType>,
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
    pub gps_ok_before: Option<f64>,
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
    Feet(f64),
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
