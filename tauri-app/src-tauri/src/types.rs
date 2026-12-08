use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[repr(u16)]
pub enum Command {
    Data = 0,
    RefreshPresentMonApps = 1,
    SelectPresentMonApp = 2,
    PresentMonApps = 3,
    SelectPollingRate = 4,
    HardwareStatus = 6,
    SensorCatalog = 9,
    SensorValues = 10,
}

impl TryFrom<u16> for Command {
    type Error = String;
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Command::Data),
            1 => Ok(Command::RefreshPresentMonApps),
            2 => Ok(Command::SelectPresentMonApp),
            3 => Ok(Command::PresentMonApps),
            4 => Ok(Command::SelectPollingRate),
            6 => Ok(Command::HardwareStatus),
            9 => Ok(Command::SensorCatalog),
            10 => Ok(Command::SensorValues),
            _ => Err(format!("Unknown command: {}", value)),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize_repr, Deserialize_repr, PartialEq)]
#[repr(u32)]
pub enum HardwareType {
    Motherboard = 0,
    SuperIO = 1,
    Cpu = 2,
    Memory = 3,
    GpuNvidia = 4,
    GpuAmd = 5,
    GpuIntel = 6,
    Storage = 7,
    Network = 8,
    Cooler = 9,
    EmbeddedController = 10,
    Psu = 11,
    Battery = 12,
    Unknown = 13,
}

impl From<u32> for HardwareType {
    fn from(value: u32) -> Self {
        match value {
            0 => HardwareType::Motherboard,
            1 => HardwareType::SuperIO,
            2 => HardwareType::Cpu,
            3 => HardwareType::Memory,
            4 => HardwareType::GpuNvidia,
            5 => HardwareType::GpuAmd,
            6 => HardwareType::GpuIntel,
            7 => HardwareType::Storage,
            8 => HardwareType::Network,
            9 => HardwareType::Cooler,
            10 => HardwareType::EmbeddedController,
            11 => HardwareType::Psu,
            12 => HardwareType::Battery,
            _ => HardwareType::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize_repr, Deserialize_repr, PartialEq)]
#[repr(u32)]
pub enum SensorType {
    Voltage = 0,
    Current = 1,
    Power = 2,
    Clock = 3,
    Temperature = 4,
    Load = 5,
    Frequency = 6,
    Fan = 7,
    Flow = 8,
    Control = 9,
    Level = 10,
    Factor = 11,
    Data = 12,
    SmallData = 13,
    Throughput = 14,
    TimeSpan = 15,
    Energy = 16,
    Noise = 17,
    Unknown = 18,
}

impl From<u32> for SensorType {
    fn from(value: u32) -> Self {
        match value {
            0 => SensorType::Voltage,
            1 => SensorType::Current,
            2 => SensorType::Power,
            3 => SensorType::Clock,
            4 => SensorType::Temperature,
            5 => SensorType::Load,
            6 => SensorType::Frequency,
            7 => SensorType::Fan,
            8 => SensorType::Flow,
            9 => SensorType::Control,
            10 => SensorType::Level,
            11 => SensorType::Factor,
            12 => SensorType::Data,
            13 => SensorType::SmallData,
            14 => SensorType::Throughput,
            15 => SensorType::TimeSpan,
            16 => SensorType::Energy,
            17 => SensorType::Noise,
            _ => SensorType::Unknown,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hardware {
    pub name: String,
    pub identifier: String,
    #[serde(rename = "hardwareType")]
    pub hardware_type: HardwareType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sensor {
    pub name: String,
    pub identifier: String,
    #[serde(rename = "hardwareIdentifier")]
    pub hardware_identifier: String,
    #[serde(rename = "sensorType")]
    pub sensor_type: SensorType,
    pub value: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareMonitorData {
    pub hardwares: Vec<Hardware>,
    pub sensors: Vec<Sensor>,
    #[serde(rename = "lastPollTime")]
    pub last_poll_time: i64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ProgressType {
    Circular,
    Bar,
    None,
}

impl Default for ProgressType {
    fn default() -> Self {
        ProgressType::Circular
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Boundaries {
    pub low: u32,
    pub medium: u32,
    pub high: u32,
}

impl Default for Boundaries {
    fn default() -> Self {
        Boundaries {
            low: 60,
            medium: 80,
            high: 90,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorConfig {
    #[serde(rename = "isEnabled")]
    pub is_enabled: bool,
    #[serde(rename = "customReadingId")]
    pub custom_reading_id: String,
}

impl Default for SensorConfig {
    fn default() -> Self {
        SensorConfig {
            is_enabled: true,
            custom_reading_id: String::new(),
        }
    }
}

/// A `SensorConfig` that starts switched off, for readings added after release.
///
/// Two things depend on this. First, `#[serde(default = ...)]` on the fields
/// using it is load-bearing, not tidiness: every settings.json written before
/// these fields existed omits them, a missing field fails the whole parse, and
/// `Settings::load_from_file` quarantines an unparseable file — so without a
/// default, upgrading would wipe every setting the user has. Second, the
/// default has to be `false` where `SensorConfig::default()` is `true`,
/// because an upgrade must not add readings to an overlay the user has
/// already sized and positioned without being asked.
fn sensor_config_disabled() -> SensorConfig {
    SensorConfig {
        is_enabled: false,
        custom_reading_id: String::new(),
    }
}

// Mirrors the TS FramerateSensorConfig: SensorConfig + the PresentMon app
// filter. `default` on target_app_name keeps existing saved settings loadable
// (older builds didn't write the field).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FramerateSensorConfig {
    #[serde(rename = "isEnabled")]
    pub is_enabled: bool,
    #[serde(rename = "customReadingId")]
    pub custom_reading_id: String,
    #[serde(rename = "targetAppName", default)]
    pub target_app_name: String,
}

impl Default for FramerateSensorConfig {
    fn default() -> Self {
        FramerateSensorConfig {
            is_enabled: true,
            custom_reading_id: String::new(),
            target_app_name: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphSensorConfig {
    #[serde(rename = "isEnabled")]
    pub is_enabled: bool,
    #[serde(rename = "customReadingId")]
    pub custom_reading_id: String,
    pub boundaries: Boundaries,
}

impl Default for GraphSensorConfig {
    fn default() -> Self {
        GraphSensorConfig {
            is_enabled: true,
            custom_reading_id: String::new(),
            boundaries: Boundaries::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorsConfig {
    pub framerate: FramerateSensorConfig,
    pub frametime: SensorConfig,
    #[serde(rename = "onePercentLow", default = "sensor_config_disabled")]
    pub one_percent_low: SensorConfig,
    #[serde(rename = "zeroPointOnePercentLow", default = "sensor_config_disabled")]
    pub zero_point_one_percent_low: SensorConfig,
    #[serde(rename = "cpuTemp")]
    pub cpu_temp: GraphSensorConfig,
    #[serde(rename = "cpuUsage")]
    pub cpu_usage: GraphSensorConfig,
    #[serde(rename = "cpuConsumption")]
    pub cpu_consumption: SensorConfig,
    #[serde(rename = "cpuClock", default = "sensor_config_disabled")]
    pub cpu_clock: SensorConfig,
    #[serde(rename = "gpuTemp")]
    pub gpu_temp: GraphSensorConfig,
    #[serde(rename = "gpuUsage")]
    pub gpu_usage: GraphSensorConfig,
    #[serde(rename = "vramUsage")]
    pub vram_usage: GraphSensorConfig,
    #[serde(rename = "gpuConsumption")]
    pub gpu_consumption: SensorConfig,
    #[serde(rename = "gpuClock", default = "sensor_config_disabled")]
    pub gpu_clock: SensorConfig,
    #[serde(rename = "totalVramUsed")]
    pub total_vram_used: SensorConfig,
    #[serde(rename = "ramUsage")]
    pub ram_usage: GraphSensorConfig,
    #[serde(rename = "upRate")]
    pub up_rate: SensorConfig,
    #[serde(rename = "downRate")]
    pub down_rate: SensorConfig,
}

// Fresh-install sensor defaults. Mirrors DEFAULT_SETTINGS.sensors in types.ts,
// which the Help tab's reset applies, so both paths land on the same overlay.
impl Default for SensorsConfig {
    fn default() -> Self {
        SensorsConfig {
            framerate: FramerateSensorConfig::default(),
            frametime: sensor_config_disabled(),
            one_percent_low: sensor_config_disabled(),
            zero_point_one_percent_low: sensor_config_disabled(),
            cpu_temp: GraphSensorConfig::default(),
            cpu_usage: GraphSensorConfig::default(),
            cpu_consumption: sensor_config_disabled(),
            cpu_clock: sensor_config_disabled(),
            gpu_temp: GraphSensorConfig::default(),
            gpu_usage: GraphSensorConfig::default(),
            vram_usage: GraphSensorConfig::default(),
            gpu_consumption: sensor_config_disabled(),
            gpu_clock: sensor_config_disabled(),
            total_vram_used: SensorConfig::default(),
            ram_usage: GraphSensorConfig::default(),
            up_rate: sensor_config_disabled(),
            down_rate: sensor_config_disabled(),
        }
    }
}

fn default_pill_opacity() -> f32 { 0.3 }
fn default_font_size_value() -> f32 { 18.0 }
fn default_font_size_label() -> f32 { 12.0 }
fn default_number_font_size() -> f32 { 14.0 }
fn default_number_label_font_size() -> f32 { 10.0 }
fn default_font_weight() -> u16 { 500 }
fn default_temperature_unit() -> String { "C".to_string() }
// Empty, not "system": a file without themeMode predates the field, and the app
// seeds it from that file's isDarkTheme. New installs get "system" from Default.
fn default_theme_mode() -> String { String::new() }
fn default_graph_type() -> String { "ring".to_string() }
fn default_use_custom_position() -> bool { true }

// Every field the TypeScript OverlaySettings interface defines must also live
// here, or serde silently drops it during save_settings deserialization. The
// overlay window then receives a stripped payload via the settings-changed
// event and ends up with `undefined` for any field Rust doesn't know about —
// which breaks F/C, custom-position drag, theme mode, etc.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlaySettings {
    #[serde(rename = "isDarkTheme")]
    pub is_dark_theme: bool,
    #[serde(rename = "isMeterLight", default)]
    pub is_meter_light: bool,
    #[serde(rename = "themeMode", default = "default_theme_mode")]
    pub theme_mode: String,
    #[serde(rename = "temperatureUnit", default = "default_temperature_unit")]
    pub temperature_unit: String,
    #[serde(rename = "isHorizontal")]
    pub is_horizontal: bool,
    #[serde(rename = "useCustomPosition", default = "default_use_custom_position")]
    pub use_custom_position: bool,
    #[serde(rename = "positionIndex")]
    pub position_index: u8,
    #[serde(rename = "selectedDisplayIndex")]
    pub selected_display_index: u8,
    #[serde(rename = "progressType")]
    pub progress_type: ProgressType,
    #[serde(rename = "graphType", default = "default_graph_type")]
    pub graph_type: String,
    #[serde(rename = "positionX")]
    pub position_x: i32,
    #[serde(rename = "positionY")]
    pub position_y: i32,
    pub opacity: f32,
    #[serde(rename = "pillOpacity", default = "default_pill_opacity")]
    pub pill_opacity: f32,
    #[serde(rename = "fontSizeValue", default = "default_font_size_value")]
    pub font_size_value: f32,
    #[serde(rename = "fontSizeLabel", default = "default_font_size_label")]
    pub font_size_label: f32,
    #[serde(rename = "numberFontSize", default = "default_number_font_size")]
    pub number_font_size: f32,
    #[serde(rename = "numberLabelFontSize", default = "default_number_label_font_size")]
    pub number_label_font_size: f32,
    #[serde(rename = "fontWeight", default = "default_font_weight")]
    pub font_weight: u16,
    #[serde(rename = "labelFontWeight", default = "default_font_weight")]
    pub label_font_weight: u16,
    #[serde(rename = "pollingRate")]
    pub polling_rate: u64,
    #[serde(rename = "isLoggingEnabled")]
    pub is_logging_enabled: bool,
    // Burn-in mitigation: when true the overlay is nudged a few pixels on a
    // slow cycle (applied entirely on the JS side). `default` keeps older save
    // files loading cleanly. Must live here or serde drops it on save (see the
    // struct comment above).
    #[serde(rename = "pixelShift", default)]
    pub pixel_shift: bool,
    #[serde(rename = "pixelShiftDistance", default = "default_pixel_shift_distance")]
    pub pixel_shift_distance: u32,
    #[serde(rename = "pixelShiftInterval", default = "default_pixel_shift_interval")]
    pub pixel_shift_interval: u32,
    // Hardware identifier of the GPU every GPU reading is taken from, e.g.
    // "/gpu-nvidia/0". Empty means "not chosen yet", which the app resolves on
    // load. Machines with one GPU never show the control that sets this.
    // `default` keeps older save files loading, and it must live here or serde
    // drops it on save (see the struct comment above).
    #[serde(rename = "selectedGpuId", default)]
    pub selected_gpu_id: String,
    // Global shortcut that starts/stops a percentile-low recording, as a
    // `global-hotkey` accelerator. Empty = unbound, nothing registered.
    //
    // `default` here is NOT `String::new()`: a settings.json written before
    // this field existed comes from a build where Alt+F11 was hardcoded, so
    // defaulting to empty would silently unbind a working shortcut on
    // upgrade. It defaults to the same combo that build registered. Must
    // live here or serde drops it on save (see the struct comment above).
    #[serde(rename = "recordingShortcut", default = "default_recording_shortcut")]
    pub recording_shortcut: String,
    // Global shortcut that shows/hides the overlay. Same reasoning as
    // recording_shortcut for why the default is the previously-hardcoded
    // combo rather than empty.
    #[serde(rename = "overlayShortcut", default = "default_overlay_shortcut")]
    pub overlay_shortcut: String,
    pub sensors: SensorsConfig,
}

/// The recording shortcut this app shipped with, before it was configurable.
/// Mirrors RECORDING_SHORTCUT_DEFAULT in types.ts.
pub fn default_recording_shortcut() -> String {
    "Alt+F11".to_string()
}

/// The show/hide-overlay shortcut this app shipped with, before it was
/// configurable. Mirrors OVERLAY_SHORTCUT_DEFAULT in types.ts.
pub fn default_overlay_shortcut() -> String {
    "Ctrl+Alt+F10".to_string()
}

impl Default for OverlaySettings {
    fn default() -> Self {
        OverlaySettings {
            is_dark_theme: false,
            is_meter_light: false,
            theme_mode: "system".to_string(),
            temperature_unit: "C".to_string(),
            is_horizontal: true,
            use_custom_position: false,
            // Top center preset. Mirrors DEFAULT_SETTINGS in types.ts.
            position_index: 1,
            selected_display_index: 0,
            progress_type: ProgressType::Circular,
            graph_type: "ring".to_string(),
            position_x: 0,
            position_y: 0,
            // Middle of the 0.1-1.0 opacity slider. Mirrors DEFAULT_SETTINGS.
            opacity: 0.55,
            pill_opacity: 0.3,
            font_size_value: 18.0,
            font_size_label: 12.0,
            number_font_size: 14.0,
            number_label_font_size: 10.0,
            font_weight: 500,
            label_font_weight: 500,
            polling_rate: 1000,
            is_logging_enabled: false,
            pixel_shift: false,
            pixel_shift_distance: default_pixel_shift_distance(),
            pixel_shift_interval: default_pixel_shift_interval(),
            selected_gpu_id: String::new(),
            recording_shortcut: default_recording_shortcut(),
            overlay_shortcut: default_overlay_shortcut(),
            sensors: SensorsConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppPreferences {
    #[serde(rename = "adminConsent")]
    pub admin_consent: bool,
    #[serde(rename = "startMinimized")]
    pub start_minimized: bool,
    #[serde(rename = "soundEffects", default = "default_sound_effects")]
    pub sound_effects: bool,
}

fn default_sound_effects() -> bool { true }

impl Default for AppPreferences {
    fn default() -> Self {
        AppPreferences {
            admin_consent: false,
            start_minimized: false,
            sound_effects: true,
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status")]
#[serde(rename_all = "kebab-case")]
pub enum UpdateState {
    NotAvailable,
    Available { version: String },
    Downloading { version: String, progress: f32 },
    Ready { version: String },
    Error { message: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipeStatus {
    pub connected: bool,
}

/// What the supervisor has observed about the HardwareMonitor child process.
///
/// The frontend cannot tell a slow start from a broken one by waiting, because
/// no reading exists until the sidecar finishes enumerating hardware (measured
/// at up to 13.7s). This is the evidence it uses instead: a sidecar that will
/// not spawn, or that keeps exiting, is a real failure, while silence from a
/// process that is still running is just startup.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SidecarStatus {
    /// Times the sidecar has exited since the app started.
    pub exits: u32,
    /// Why the last spawn attempt failed, if it did.
    pub spawn_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub primary: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_shift_defaults_and_round_trip() {
        let mut value = serde_json::to_value(OverlaySettings::default()).unwrap();
        value.as_object_mut().unwrap().remove("pixelShiftDistance");
        value.as_object_mut().unwrap().remove("pixelShiftInterval");
        let mut loaded: OverlaySettings = serde_json::from_value(value).unwrap();
        assert_eq!(loaded.pixel_shift_distance, 3);
        assert_eq!(loaded.pixel_shift_interval, 120);
        loaded.pixel_shift_distance = 4;
        loaded.pixel_shift_interval = 300;
        let restored: OverlaySettings = serde_json::from_str(&serde_json::to_string(&loaded).unwrap()).unwrap();
        assert_eq!(restored.pixel_shift_distance, 4);
        assert_eq!(restored.pixel_shift_interval, 300);
    }

    #[test]
    fn clock_settings_upgrade_and_round_trip() {
        let mut value = serde_json::to_value(OverlaySettings::default()).unwrap();
        value["sensors"].as_object_mut().unwrap().remove("cpuClock");
        value["sensors"].as_object_mut().unwrap().remove("gpuClock");
        let mut loaded: OverlaySettings = serde_json::from_value(value).unwrap();
        assert!(!loaded.sensors.cpu_clock.is_enabled);
        assert!(!loaded.sensors.gpu_clock.is_enabled);
        loaded.sensors.gpu_clock.is_enabled = true;
        loaded.sensors.gpu_clock.custom_reading_id = "/gpu-nvidia/0/clock/0".into();
        let restored: OverlaySettings = serde_json::from_str(&serde_json::to_string(&loaded).unwrap()).unwrap();
        assert!(restored.sensors.gpu_clock.is_enabled);
        assert_eq!(restored.sensors.gpu_clock.custom_reading_id, "/gpu-nvidia/0/clock/0");
    }

    /// The settings file is written by deserialising the app's JSON into
    /// OverlaySettings and serialising it straight back out, so any field the
    /// struct does not model is dropped on the first save. That is silent, and
    /// it costs the user their setting, so the GPU choice is pinned by a test
    /// rather than by the comment next to it.
    #[test]
    fn the_selected_gpu_survives_a_save_and_load_round_trip() {
        let settings = OverlaySettings {
            selected_gpu_id: "/gpu-nvidia/0".to_string(),
            ..Default::default()
        };

        let json = serde_json::to_string(&settings).expect("serialise");
        assert!(
            json.contains("\"selectedGpuId\":\"/gpu-nvidia/0\""),
            "the app reads this key name, not the Rust field name: {json}"
        );

        let restored: OverlaySettings = serde_json::from_str(&json).expect("deserialise");
        assert_eq!(restored.selected_gpu_id, "/gpu-nvidia/0");
    }

    /// A file from before themeMode existed must come through with it empty, so
    /// the app keeps that user's light/dark choice instead of the "system"
    /// default that only new installs and Reset should get.
    #[test]
    fn a_settings_file_written_before_theme_mode_keeps_its_theme() {
        let mut without = serde_json::to_value(OverlaySettings::default()).expect("to value");
        without.as_object_mut().expect("object").remove("themeMode");
        without["isDarkTheme"] = serde_json::Value::Bool(true);

        let loaded: OverlaySettings = serde_json::from_value(without).expect("deserialise");
        assert_eq!(loaded.theme_mode, "");
        assert!(loaded.is_dark_theme);
        assert_eq!(OverlaySettings::default().theme_mode, "system");
    }

    /// Every settings file written before this field existed lacks the key.
    /// Without `default` on it, serde rejects the whole file and the user is
    /// silently reset to defaults on upgrade.
    #[test]
    fn a_settings_file_written_before_the_gpu_field_still_loads() {
        let mut without = serde_json::to_value(OverlaySettings::default()).expect("to value");
        without
            .as_object_mut()
            .expect("object")
            .remove("selectedGpuId")
            .expect("the key should have been there to remove");

        let loaded: OverlaySettings =
            serde_json::from_value(without).expect("an older settings file must still load");

        assert_eq!(loaded.selected_gpu_id, "");
    }
}

/// Sidecar progress is independent of sensor packets: a connected pipe is not
/// proof that a hardware read succeeded. Unknown states fail deserialization.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareStatus {
    pub state: HardwareState,
    pub stage: String,
    pub elapsed_ms: u64,
    #[serde(default, skip_serializing)]
    pub supports_monitoring_demand: bool,
    #[serde(default, skip_serializing)]
    pub sensor_protocol_version: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HardwareState {
    Starting,
    Ready,
    Delayed,
    Failed,
}
fn default_pixel_shift_distance() -> u32 { 3 }
fn default_pixel_shift_interval() -> u32 { 120 }

#[cfg(test)]
mod sound_preferences_tests {
    use super::AppPreferences;

    #[test]
    fn old_preferences_keep_existing_values_and_default_sound_on() {
        let prefs: AppPreferences = serde_json::from_str(r#"{"adminConsent":true,"startMinimized":true}"#).unwrap();
        assert!(prefs.admin_consent && prefs.start_minimized && prefs.sound_effects);
    }

    #[test]
    fn muted_preferences_survive_serialization() {
        let prefs = AppPreferences { sound_effects: false, ..AppPreferences::default() };
        let json = serde_json::to_string(&prefs).unwrap();
        let restored: AppPreferences = serde_json::from_str(&json).unwrap();
        assert!(!restored.sound_effects);
        assert!(json.contains("soundEffects"));
    }
}
