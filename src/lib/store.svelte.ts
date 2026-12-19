// Central app state using Svelte 5 runes.
// `$state` makes fields reactive: every component that reads them updates automatically.
import { listen } from "@tauri-apps/api/event";
import { api, type LogFile, type LogLines, type ServiceInfo, type UnitId } from "./api";

const MAX_LINES = 2000;

export interface Toast {
  message: string;
  kind: "error" | "success" | "info";
}

class Rig {
  root = $state("");
  services = $state<ServiceInfo[]>([]);
  phpmyadmin = $state<string | null>(null);
  phpmyadminVersions = $state<string[]>([]);
  phpmyadminLinked = $state(false);
  logFiles = $state<LogFile[]>([]);
  logs = $state<Record<string, string[]>>({});
  toast = $state<Toast | null>(null);
  https = $state(false);
  composer = $state<string | null>(null);
  adminer = $state<string | null>(null);
  adminerVersions = $state<string[]>([]);
  adminerLinked = $state(false);
  node = $state<string | null>(null);
  /** Units hidden on the services page (stored in anvil.json) */
  hidden = $state<UnitId[]>([]);
  /** Show hidden units anyway, for this session only */
  showHidden = $state(false);
  /** Ticks every second so uptimes keep counting */
  now = $state(Date.now());

  #toastTimer: ReturnType<typeof setTimeout> | undefined;

  async init() {
    this.hidden = (await api.getPreferences()).hiddenUnits;
    await this.load();
    await this.refreshLogFiles();

    await listen<ServiceInfo>("service-changed", (e) => this.#upsert(e.payload));
    await listen<LogLines>("log-lines", (e) => this.#append(e.payload));

    setInterval(() => (this.now = Date.now()), 1000);
  }

  async load() {
    const overview = await api.overview();
    this.root = overview.root;
    this.services = overview.services;
    this.phpmyadmin = overview.phpmyadmin;
    this.phpmyadminVersions = overview.phpmyadminVersions;
    this.phpmyadminLinked = overview.phpmyadminLinked;
    this.https = overview.https;
    this.composer = overview.composer;
    this.adminer = overview.adminer;
    this.adminerVersions = overview.adminerVersions;
    this.adminerLinked = overview.adminerLinked;
    this.node = overview.node;
  }

  isHidden(id: UnitId) {
    return this.hidden.includes(id);
  }

  async setHidden(id: UnitId, hide: boolean) {
    const next = this.hidden.filter((h) => h !== id);
    if (hide) next.push(id);
    this.hidden = next;
    await this.run(() => api.setHiddenUnits(next));
  }

  async refreshLogFiles() {
    this.logFiles = await api.listLogs();
  }

  async loadLog(name: string) {
    this.logs[name] = await api.readLog(name, 500);
  }

  async clearLog(name: string) {
    await this.run(() => api.clearLog(name));
    this.logs[name] = [];
  }

  /** Runs an action and shows errors as a notice in the bottom right. Returns false on error. */
  async run(action: () => Promise<unknown>): Promise<boolean> {
    try {
      await action();
      return true;
    } catch (error) {
      this.notify(String(error));
      return false;
    }
  }

  /** Errors stay until they are closed, so they can be read in full; everything else disappears. */
  notify(message: string, kind: Toast["kind"] = "error") {
    this.toast = { message, kind };
    clearTimeout(this.#toastTimer);
    if (kind !== "error") this.#toastTimer = setTimeout(() => (this.toast = null), 4000);
  }

  dismissToast() {
    clearTimeout(this.#toastTimer);
    this.toast = null;
  }

  #upsert(info: ServiceInfo) {
    const index = this.services.findIndex((s) => s.id === info.id);
    if (index >= 0) this.services[index] = info;
    // Apache rewrites httpd.conf on start: are phpMyAdmin and Adminer included now?
    if (info.id === "apache" && info.status === "running") this.run(() => this.load());
  }

  #append({ file, lines }: LogLines) {
    if (!this.logFiles.some((f) => f.name === file)) this.refreshLogFiles();
    const current = this.logs[file];
    if (!current) return; // never viewed: loaded completely when opened
    const next = current.concat(lines);
    this.logs[file] = next.length > MAX_LINES ? next.slice(-MAX_LINES) : next;
  }
}

export const rig = new Rig();

export function formatUptime(ms: number): string {
  const s = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  if (h > 0) return `${h} h ${m} min`;
  if (m > 0) return `${m} min`;
  return `${s} s`;
}

/** Roughly classify a log line, for coloring */
export function levelOf(line: string): "error" | "warn" | "info" {
  if (/\b(error|fatal|crit|emerg|alert)\b|\[error\]|PHP Fatal|PHP Parse/i.test(line)) return "error";
  if (/\b(warn|warning|deprecated)\b|\[warn\]|PHP (Warning|Deprecated)/i.test(line)) return "warn";
  return "info";
}
