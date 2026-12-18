/** Shapes of `lba/1` (`docs/api.md`) as the manager's commands return them; only what the window uses. */

export type RunStatus = "stopped" | "starting" | "running" | "stopping" | "crashed";

export type OsName = "windows" | "macos";

export type ProfileColor = "gray" | "red" | "orange" | "yellow" | "green" | "teal" | "blue" | "purple" | "pink";

/** One row of the profile list (`ProfileSummary`). */
export interface ProfileSummary {
  id: string;
  name: string;
  folder?: string;
  tags?: string[];
  labels?: Record<string, string>;
  color?: ProfileColor;
  os: OsName;
  /** Id of its proxy in the proxy list. */
  proxy?: string;
  status: RunStatus;
  revision: number;
  /** Handed over to another user; does not start until reclaimed. */
  transferred?: boolean;
  /** RFC 3339. */
  last_started_at?: string;
}

/** A row as the window keeps it: the summary and why the last start failed or the engine stopped. */
export interface ProfileRow extends ProfileSummary {
  error?: string;
}

/** The exit of a proxy as seen from the internet. */
export interface ProxyExit {
  ips: string[];
  country: string;
  city?: string;
  udp: boolean;
}

export interface ProxyCheck {
  ok: boolean;
  checked_at: string;
  latency_ms?: number;
  exit?: ProxyExit;
  error?: string;
}

export type ProxyProtocol = "http" | "https" | "socks4" | "socks4a" | "socks5";

export interface ProxyInfo {
  id: string;
  name?: string;
  protocol: ProxyProtocol;
  host: string;
  port: number;
  used_by: number;
  rotate_url?: string;
  last_check?: ProxyCheck;
}

/** `proxies.import`: what was added, and each rejected line's number (from 1) and reason. */
export interface ProxyImportResult {
  added: ProxyInfo[];
  skipped: { line: number; reason: string }[];
}

export interface ServiceStatus {
  version: string;
  api_versions: string[];
  os: OsName;
  arch: "x86_64" | "arm64";
  data_dir: string;
  profiles: number;
  running: number;
  /** Installed engine versions, newest first. */
  engines: string[];
  clients: { name: string; since: string }[];
  remote_access: boolean;
}

export interface ServiceView {
  status: ServiceStatus;
  hello: { version: string; service: string; client: string; methods: string[]; events: string[] };
  /** The manager's own `name/version`. */
  client: string;
}

/** An `lba/1` error kind, or `unreachable` when the service did not answer. */
export interface CommandError {
  kind: string;
  message: string;
  detail?: string;
}

/** What happened to one item of a bulk action. */
export interface Outcome {
  id: string;
  error?: CommandError;
}

/** What a generated model must fit (`fingerprint.generate` params). */
export interface FingerprintRequest {
  /** Absent: the OS of this computer. */
  os?: OsName;
  /** This computer's real values (noise stays on). */
  like_host?: boolean;
  /** Two-letter code of the country the device should fit (usually the proxy's exit). */
  country?: string;
  class?: "desktop" | "laptop";
  /** Seed of the generator and of the noise; random when absent. */
  seed?: string;
  /** Values the result must have. */
  constraints?: { cores?: number; memory_gb?: number; screen?: { width: number; height: number }; gpu_vendor?: string };
}

/** The parts of a device model the window shows; the rest travels as it is. */
export interface DeviceModel {
  os: { name: OsName; version: string; build: string; arch: string };
  browser: { brand: string; version: string };
  cpu: { cores: number };
  memory_gb: number;
  gpu: { set: string };
  screens: { width: number; height: number; dpr: number; refresh_hz: number; internal: boolean }[];
  battery: unknown;
  storage_gb: number;
  fonts: { set: string };
  voices: { set: string };
  [rest: string]: unknown;
}

export type FindingLevel = "error" | "warning" | "info";

export interface Finding {
  rule: string;
  level: FindingLevel;
  message_key: string;
  field: string;
  args?: Record<string, string>;
}

/** The validator's verdict: 100 without findings. */
export interface ValidationReport {
  score: number;
  findings: Finding[];
}

export interface GeneratedFingerprint {
  device: DeviceModel;
  noise: { seed: string; canvas: boolean; webgl: boolean; audio: boolean; client_rects: boolean };
  report: ValidationReport;
}

/** A whole profile (`lbp/1` `profile.json`); sections the editor does not know travel as they are. */
export interface Profile {
  id: string;
  name: string;
  folder?: string;
  tags?: string[];
  labels?: Record<string, string>;
  color?: ProfileColor;
  notes?: string;
  revision: number;
  device: DeviceModel;
  locale: { languages: "auto" | string[]; timezone: string; geolocation: unknown };
  network: { proxy?: string; webrtc: string; quic: string; blocking?: Record<string, boolean> };
  noise: GeneratedFingerprint["noise"];
  behavior: Record<string, unknown>;
  start: { window_mode: "offscreen" | "visible"; restore_session: boolean; urls?: string[]; extensions?: string[] };
  automation: { cdp: boolean };
  diagnostics?: Record<string, unknown>;
  /** Fields the user fixed by hand (ADR 0009): Regenerate keeps them. */
  locks?: string[];
  [rest: string]: unknown;
}

/** `profiles.get`: the profile, its pinned values and its run status. */
export interface ProfileInfo {
  profile: Profile;
  state: { resolved?: { exit?: ProxyExit; [rest: string]: unknown }; [rest: string]: unknown };
  status: RunStatus;
  creator: string;
  error?: string;
  cdp_url?: string;
}

/** The sections of `profiles.update` (each replaces the stored one whole). */
/** What the editor saves of a profile's identity (`profiles.update` `meta`, replaced whole). */
export interface ProfileMeta {
  name: string;
  folder?: string;
  tags: string[];
  labels: Record<string, string>;
  color?: ProfileColor;
  notes: string;
}

export type ProfileSections = Partial<Pick<Profile, "device" | "locale" | "network" | "noise" | "behavior" | "start" | "automation" | "locks">> & {
  meta?: ProfileMeta;
};

/** A set of the device catalogue to choose from (`fingerprint.catalog.list`). */
export interface CatalogSet {
  kind: "gpu" | "fonts" | "voices";
  set: { set: string; version: number };
  os: OsName;
  title: string;
}

/** New profiles: one per name; each gets its own seed and noise. */
export interface Draft {
  names: string[];
  folder?: string;
  tags?: string[];
  fingerprint?: FingerprintRequest;
  /** A model the user looked at, used as it is (one profile). */
  device?: DeviceModel;
  /** Proxy URLs, given to the profiles in turn. */
  proxies?: string[];
}

/** How far a bulk action the window follows is (`bulk-progress`). */
export interface Progress {
  operation: string;
  total: number;
  done: number;
  failed: number;
  finished: boolean;
}

/** One `lba/1` event as the service sent it. */
export interface Notice {
  method: string;
  params: Record<string, unknown>;
}

export interface Link {
  connected: boolean;
  service: string | null;
}

/** `service.settings` (`service.json`). */
export interface ServiceSettings {
  host_mode: "auto" | "isolated" | "pooled";
  pool_size: number;
  engine_updates: "auto" | "notify" | "off";
  /** `"latest"`, `"dev"` or an installed version. */
  default_engine: string;
  remote_access: { enabled: boolean; port?: number; all_interfaces: boolean };
  ip_check_services?: string[];
  dns_over_https: { url: string; addresses?: string[] };
  geoip_database?: string;
  idle_exit_minutes: number;
}
