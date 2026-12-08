import { PIXEL_SHIFT_DEFAULT_DISTANCE, PIXEL_SHIFT_DEFAULT_INTERVAL } from "./pixel-shift";

export enum HardwareType {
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

export enum SensorType {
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

export type ProgressType = "circular" | "bar" | "none";

export interface Boundaries {
  low: number;
  medium: number;
  high: number;
}

export interface SensorConfig {
  isEnabled: boolean;
  customReadingId: string;
}

export interface GraphSensorConfig extends SensorConfig {
  boundaries: Boundaries;
}

// Framerate carries an extra targetAppName: the PresentMon app to filter on
// (e.g. "MyGame.exe", or "" for Auto = foreground window). This is decoupled
// from customReadingId, which still names the sensor identifier the overlay
// reads its FPS value from (e.g. "/presentmon/displayed").
export interface FramerateSensorConfig extends SensorConfig {
  targetAppName: string;
}

export interface SensorsConfig {
  framerate: FramerateSensorConfig;
  frametime: SensorConfig;
  onePercentLow: SensorConfig;
  zeroPointOnePercentLow: SensorConfig;
  cpuTemp: GraphSensorConfig;
  cpuUsage: GraphSensorConfig;
  cpuConsumption: SensorConfig;
  cpuClock: SensorConfig;
  gpuTemp: GraphSensorConfig;
  gpuUsage: GraphSensorConfig;
  vramUsage: GraphSensorConfig;
  gpuConsumption: SensorConfig;
  gpuClock: SensorConfig;
  totalVramUsed: SensorConfig;
  ramUsage: GraphSensorConfig;
  upRate: SensorConfig;
  downRate: SensorConfig;
}

export type TemperatureUnit = "C" | "F";
export type ThemeMode = "light" | "dark" | "system";
export type GraphType = "ring" | "bar";

export interface OverlaySettings {
  isDarkTheme: boolean;
  isMeterLight: boolean;
  themeMode: ThemeMode;
  temperatureUnit: TemperatureUnit;
  isHorizontal: boolean;
  useCustomPosition: boolean;
  positionIndex: number;
  selectedDisplayIndex: number;
  progressType: ProgressType;
  graphType: GraphType;
  positionX: number;
  positionY: number;
  opacity: number;
  pillOpacity: number;
  fontSizeValue: number;
  fontSizeLabel: number;
  numberFontSize: number;
  numberLabelFontSize: number;
  fontWeight: number;
  labelFontWeight: number;
  pollingRate: number;
  isLoggingEnabled: boolean;
  // When true, the overlay is nudged a few pixels on a slow cycle to spread
  // OLED wear (burn-in mitigation). See pixel-shift logic in OverlayApp.
  pixelShift: boolean;
  pixelShiftDistance: number;
  pixelShiftInterval: number;
  /**
   * Hardware identifier of the GPU every GPU reading is taken from, e.g.
   * "/gpu-nvidia/0". Empty means "not chosen yet".
   *
   * Resolved when hardware first arrives, in setSensorData, not in
   * loadSettings: which GPUs exist is not known until the sidecar reports
   * them. See resolveSelectedGpu. Machines with one GPU never see the control
   * that changes it.
   */
  selectedGpuId: string;
  /**
   * Global shortcut that starts and stops a percentile-low recording, as a
   * `global-hotkey` accelerator ("Alt+F11", "Ctrl+Shift+KeyR"). Empty means
   * unbound — nothing is registered and the field shows "Add shortcut".
   *
   * ONE key for both lows, not one each: they are two queries against one
   * frametime histogram, so there is a single run to start and stop. That is
   * why Figma 2819:8960 binds it once in Settings rather than under each low
   * in Stats — see shortcuts.rs for the whole contract.
   *
   * Defaults to the combo the app already had hardcoded, so an upgrade binds
   * exactly what was bound before rather than silently dropping it. See
   * RECORDING_SHORTCUT_DEFAULT.
   */
  recordingShortcut: string;
  /**
   * Global shortcut that shows and hides the overlay. Same accelerator format
   * and same empty-means-unbound rule as recordingShortcut.
   *
   * Configurable as of the Settings "Shortcuts" card (Figma 2792:5811). Before
   * that it was hardcoded in lib.rs and the Stats tab carried a banner saying
   * what it was; the banner is gone and this card replaced it.
   */
  overlayShortcut: string;
  sensors: SensorsConfig;
}

/**
 * The shipped recording shortcut, and what the field's restore button puts
 * back. Alt+F11 because that is what lib.rs registered for the recording
 * toggle before the shortcut was configurable.
 */
export const RECORDING_SHORTCUT_DEFAULT = "Alt+F11";

/**
 * The shipped show/hide-overlay shortcut. Ctrl+Alt+F10 because that is what
 * lib.rs registered, and what the removed Stats banner advertised.
 */
export const OVERLAY_SHORTCUT_DEFAULT = "Ctrl+Alt+F10";

export interface Hardware {
  name: string;
  identifier: string;
  hardwareType: HardwareType;
}

export interface Sensor {
  name: string;
  identifier: string;
  hardwareIdentifier: string;
  sensorType: SensorType;
  value: number;
}

export interface HardwareMonitorData {
  hardwares: Hardware[];
  sensors: Sensor[];
  lastPollTime: number;
}

export interface PipeStatus {
  connected: boolean;
}

/**
 * What the Rust-side supervisor has observed about the HardwareMonitor child
 * process. This is the evidence the monitoring banner runs on: a missing
 * reading on its own means nothing during startup, but a sidecar that will not
 * start, or that keeps exiting, is a real failure worth reporting at once.
 */
export interface SidecarStatus {
  /** Times the sidecar has exited since the app started. */
  exits: number;
  /** Why the last spawn attempt failed, if it did. */
  spawnError: string | null;
}

export interface MonitorInfo {
  name: string;
  width: number;
  height: number;
  x: number;
  y: number;
  primary: boolean;
}

export interface AppPreferences {
  adminConsent: boolean;
  startMinimized: boolean;
  soundEffects: boolean;
}

export type SensorKey = keyof SensorsConfig;

// Polling intervals (ms) offered in Settings → Polling rate. Single source of
// truth — the dropdown imports this. Lower = faster updates (numbers change
// quicker), so HUD animation timings derive from the selected value.
export const POLLING_RATES = [100, 250, 500, 1000] as const;

export const DEFAULT_SETTINGS: OverlaySettings = {
  isDarkTheme: false,
  isMeterLight: false,
  themeMode: "system",
  temperatureUnit: "C",
  isHorizontal: true,
  useCustomPosition: false,
  // Top center in the Position card's preset grid (see PositionGrid PRESETS).
  positionIndex: 1,
  selectedDisplayIndex: 0,
  progressType: "circular",
  graphType: "ring",
  positionX: 0,
  positionY: 0,
  // Opacity now drives the pill background alpha (not whole-widget opacity).
  // 0.55 = the middle of the 0.1–1.0 slider; 1.0 (slider max) = solid pills.
  opacity: 0.55,
  // Legacy: pill alpha is now driven by `opacity` above. Kept on the settings
  // shape (shared with the Rust struct) but no longer read by the UI.
  pillOpacity: 0.3,
  fontSizeValue: 18,
  fontSizeLabel: 12,
  numberFontSize: 14,
  numberLabelFontSize: 10,
  fontWeight: 500,
  labelFontWeight: 500,
  pollingRate: 1000,
  isLoggingEnabled: false,
  pixelShift: false,
  pixelShiftDistance: PIXEL_SHIFT_DEFAULT_DISTANCE,
  pixelShiftInterval: PIXEL_SHIFT_DEFAULT_INTERVAL,
  selectedGpuId: "",
  recordingShortcut: RECORDING_SHORTCUT_DEFAULT,
  overlayShortcut: OVERLAY_SHORTCUT_DEFAULT,
  sensors: {
    framerate: { isEnabled: true, customReadingId: "", targetAppName: "" },
    frametime: { isEnabled: false, customReadingId: "" },
    // Off by default. These are new readings, and an upgrade that silently
    // adds two numbers to an overlay someone has already positioned and sized
    // is a change they did not ask for. The Figma settings card shows both
    // unchecked for the same reason.
    onePercentLow: { isEnabled: false, customReadingId: "" },
    zeroPointOnePercentLow: { isEnabled: false, customReadingId: "" },
    cpuTemp: { isEnabled: true, customReadingId: "", boundaries: { low: 60, medium: 80, high: 90 } },
    cpuUsage: { isEnabled: true, customReadingId: "", boundaries: { low: 60, medium: 80, high: 90 } },
    cpuConsumption: { isEnabled: false, customReadingId: "" },
    cpuClock: { isEnabled: false, customReadingId: "" },
    gpuTemp: { isEnabled: true, customReadingId: "", boundaries: { low: 60, medium: 80, high: 90 } },
    gpuUsage: { isEnabled: true, customReadingId: "", boundaries: { low: 60, medium: 80, high: 90 } },
    vramUsage: { isEnabled: true, customReadingId: "", boundaries: { low: 60, medium: 80, high: 90 } },
    gpuConsumption: { isEnabled: false, customReadingId: "" },
    gpuClock: { isEnabled: false, customReadingId: "" },
    totalVramUsed: { isEnabled: true, customReadingId: "" },
    ramUsage: { isEnabled: true, customReadingId: "", boundaries: { low: 60, medium: 80, high: 90 } },
    upRate: { isEnabled: false, customReadingId: "" },
    downRate: { isEnabled: false, customReadingId: "" },
  },
};

/** Hardware progress, sent even when no sensor readings can be produced. */
export interface HardwareStatus {
  state: "starting" | "ready" | "delayed" | "failed";
  stage: string;
  elapsedMs: number;
}
