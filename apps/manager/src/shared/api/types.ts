/** Shapes of `lba/1` (`docs/reference/api.md`) as the manager's commands return them; only what the window uses. */

import type { ProxyExit } from "./proxy-types";
import type { Route } from "./route-types";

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
  /** Set for a profile that goes through the Tor network: the country asked for and the one its last run left in. */
  tor?: { country?: string; exit?: string };
  status: RunStatus;
  /** What a `starting` profile waits for: the engine is still on its way, or the connection to Tor. */
  waiting_for?: "engine" | "tor";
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

export type { ExitSystem, ProxyCheck, ProxyExit, ProxyImportResult, ProxyInfo, ProxyProtocol } from "./proxy-types";
export type { Draft } from "./draft";
export type { LeakFinding, LeakReport, LeakVerdict } from "./leak-types";
export type { RemoteAccessStatus } from "./remote-access-types";
export type { Route, TorRoute } from "./route-types";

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
  /** Version of the Widevine module the engines get (absent while off or not downloaded yet). */
  widevine?: string;
  /** Chrome's on-device translation as the engines get it (absent while off or not downloaded yet). */
  translation_models?: { library: string; language_packs: string[] };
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

/** A kind of computer. */
export type DeviceClass = "desktop" | "laptop";

/** What a generated model must fit (`fingerprint.generate` params). */
export interface FingerprintRequest {
  /** Absent: the OS of this computer. */
  os?: OsName;
  /** This computer's real values: such profiles look like one computer. */
  like_host?: boolean;
  /** Two-letter code of the country the device should fit (usually the proxy's exit). */
  country?: string;
  class?: DeviceClass;
  /** The proxy the profile will use: those behind one get other numbers of processors. */
  proxy?: string;
  /** It will go through Tor: nobody shares its address. */
  tor?: boolean;
  /** Seed of the generator, kept as the profile's; random when absent. */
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
  /** The profile's seed (its salt); nothing is noised (ADR 0010). */
  noise: { seed: string };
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
  network: Route & { webrtc: string; quic: string; blocking?: Record<string, boolean> };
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
  /** How an imported profile compared with the sender's at its first start here. */
  continuity?: { differences: { message_key: string; args?: Record<string, string> }[] };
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

/** The device catalogue of one system: its sets, the keyboards a profile may have and the kinds of computers it can be here. */
export interface Catalog {
  sets: CatalogSet[];
  keyboards: string[];
  classes: DeviceClass[];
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
  /** How an installed engine reaches the profiles. */
  engine_pace: "step_by_step" | "at_once";
  /** `"latest"`, `"dev"` or an installed version. */
  default_engine: string;
  remote_access: { enabled: boolean; port?: number; all_interfaces: boolean; address?: string; origins?: string[] };
  ip_check_services?: string[];
  dns_over_https: { url: string; addresses?: string[] };
  geoip_database?: string;
  idle_exit_minutes: number;
  /** Google's Widevine module: fetched by the service from Google, given to the engines. */
  widevine: boolean;
  /** Chrome's on-device translation: Google's library and language packs, fetched by the service. */
  translation_models: boolean;
}
