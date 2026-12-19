// Package manager state: catalog, installed versions, running
// installations and the Visual C++ runtime.
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import {
  api,
  packagesApi,
  type Catalog,
  type Installed,
  type Product,
  type Progress,
  type Release,
  type RuntimeStatus,
} from "./api";
import { i18n } from "./i18n.svelte";
import { rig } from "./store.svelte";
import { branchOf, catalogKey } from "./versions";

/** A newer version in the same branch as an installed one, e.g. PHP 8.3.10 → 8.3.14 */
export interface Update {
  product: Product;
  from: string;
  release: Release;
}

class Packages {
  catalog = $state<Catalog | null>(null);
  catalogLoading = $state(false);
  installed = $state<Installed[]>([]);
  /** Running and finished installations, key = Progress.id */
  progress = $state<Record<string, Progress>>({});
  runtime = $state<RuntimeStatus | null>(null);
  /** Is a file currently being dragged over the window? */
  dragging = $state(false);
  /** Setting: offline mode, no internet access at all */
  offline = $state(false);
  /** Notice on the services page dismissed */
  updatesDismissed = $state(false);

  /**
   * For each installed version, the newest catalog version in the same branch,
   * provided it is newer and not installed yet.
   */
  updates = $derived.by<Update[]>(() => {
    if (!this.catalog) return [];
    const result: Update[] = [];
    for (const { product, versions } of this.installed) {
      for (const from of versions) {
        const newest = this.catalog.releases
          .filter((r) => r.product === product && branchOf(r.version, product) === branchOf(from, product))
          .sort((a, b) => catalogKey(b.version, a.version))[0];
        if (newest && catalogKey(newest.version, from) > 0 && !versions.includes(newest.version)) {
          result.push({ product, from, release: newest });
        }
      }
    }
    // Two installed versions in the same branch lead to the same update: show it only once
    return result.filter(
      (u, i) => result.findIndex((o) => o.product === u.product && o.release.version === u.release.version) === i,
    );
  });

  async init() {
    const [prefs] = await Promise.all([api.getPreferences(), this.refreshInstalled(), this.refreshRuntime()]);
    this.offline = prefs.offline;

    await listen<Progress>("install-progress", (e) => {
      this.progress[e.payload.id] = e.payload;
    });
    await listen("packages-changed", async () => {
      await this.refreshInstalled();
      await rig.load();
    });
    await listen<RuntimeStatus>("runtime-changed", (e) => {
      this.runtime = e.payload;
    });

    // Drag ZIP files directly onto the window
    await getCurrentWebview().onDragDropEvent((event) => {
      const p = event.payload;
      if (p.type === "enter" || p.type === "over") this.dragging = true;
      else if (p.type === "leave") this.dragging = false;
      else if (p.type === "drop") {
        this.dragging = false;
        const zips = p.paths.filter((path) => path.toLowerCase().endsWith(".zip"));
        if (zips.length === 0) rig.notify(i18n.t.drop.onlyZip);
        for (const path of zips) rig.run(() => packagesApi.installFile(path));
      }
    });

    // On startup: refresh online if the internet is reachable (quietly; without a
    // connection the backend serves the saved list). Offline mode never goes online.
    this.loadCatalog(!this.offline, true);
  }

  async setOffline(offline: boolean) {
    await api.setOffline(offline);
    this.offline = offline;
    // Offline: mark the list as saved; online again: refresh it right away
    await this.loadCatalog(!offline, true);
  }

  isUpdate(product: Product, version: string): boolean {
    return this.updates.some((u) => u.product === product && u.release.version === version);
  }

  /** `quiet`: don't show errors as a notice (automatic check) */
  async loadCatalog(refresh = false, quiet = false) {
    if (this.catalogLoading) return;
    this.catalogLoading = true;
    try {
      this.catalog = await packagesApi.catalog(refresh);
      this.updatesDismissed = false;
    } catch (error) {
      if (!quiet) rig.notify(String(error));
    } finally {
      this.catalogLoading = false;
    }
  }

  async refreshInstalled() {
    this.installed = await packagesApi.installed();
  }

  async refreshRuntime() {
    this.runtime = await packagesApi.runtime();
  }

  versionsOf(product: Product): string[] {
    return this.installed.find((i) => i.product === product)?.versions ?? [];
  }

  releasesOf(product: Product): Release[] {
    return this.catalog?.releases.filter((r) => r.product === product) ?? [];
  }

  progressFor(product: Product, version: string): Progress | undefined {
    return this.progress[`${product}-${version}`];
  }

  /** Installations from drag & drop or the install folder */
  get fileJobs(): Progress[] {
    return Object.values(this.progress).filter((p) => p.source !== "download");
  }

  install(release: Release) {
    if (this.offline) {
      rig.notify(i18n.t.packages.offlineBlocked);
      return;
    }
    // Give feedback immediately, not only on the first event
    this.progress[`${release.product}-${release.version}`] = {
      id: `${release.product}-${release.version}`,
      source: "download",
      product: release.product,
      version: release.version,
      phase: "downloading",
      done: 0,
      total: release.size ?? 0,
      message: null,
    };
    rig.run(() => packagesApi.install(release));
  }

  async remove(product: Product, version: string) {
    await rig.run(() => packagesApi.remove(product, version));
    delete this.progress[`${product}-${version}`];
    await this.refreshInstalled();
    await rig.load();
    await this.refreshRuntime();
  }

  dismiss(id: string) {
    delete this.progress[id];
  }

  installRuntime() {
    if (this.offline) {
      rig.notify(i18n.t.packages.offlineBlocked);
      return;
    }
    if (this.runtime) this.runtime = { ...this.runtime, installing: true, message: null };
    rig.run(() => packagesApi.installRuntime());
  }
}

export const packages = new Packages();

export function formatBytes(bytes: number | null | undefined): string {
  if (!bytes) return "";
  const mb = bytes / 1_048_576;
  return mb >= 100 ? `${Math.round(mb)} MB` : `${mb.toFixed(1).replace(".", i18n.t.decimal)} MB`;
}
