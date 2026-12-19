// Welcome tour: opens on the first start (flag `onboarded` in anvil.json, so it
// travels with the portable folder) and can be restarted from the settings.
import { api } from "./api";

/** What a tour step can point at: the views in +page.svelte plus the folder area (data-tour) */
export type TourTarget = "services" | "projects" | "logs" | "apache" | "php" | "database" | "packages" | "settings" | "folders";

/** Which navigation entries each step highlights, in order */
export const TOUR_STEPS: { id: string; targets: TourTarget[] }[] = [
  { id: "welcome", targets: [] },
  { id: "packages", targets: ["packages"] },
  { id: "services", targets: ["services"] },
  { id: "projects", targets: ["projects"] },
  { id: "config", targets: ["apache", "php", "database"] },
  { id: "tools", targets: ["logs"] },
  { id: "folders", targets: ["folders"] },
  { id: "help", targets: [] },
  { id: "done", targets: ["settings"] },
];

class Onboarding {
  open = $state(false);
  step = $state(0);

  /** Navigation entries the current step points at */
  targets = $derived<TourTarget[]>(this.open ? TOUR_STEPS[this.step].targets : []);

  async init() {
    const prefs = await api.getPreferences();
    if (!prefs.onboarded) this.start();
  }

  start() {
    this.step = 0;
    this.open = true;
  }

  next() {
    if (this.step < TOUR_STEPS.length - 1) this.step++;
    else this.finish();
  }

  back() {
    if (this.step > 0) this.step--;
  }

  /** Closing at any point (skip, Esc, finish) counts as seen */
  async finish() {
    this.open = false;
    await api.setOnboarded(true).catch(() => {});
  }
}

export const onboarding = new Onboarding();
