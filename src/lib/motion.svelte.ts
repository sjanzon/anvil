// Animations on/off: stored in anvil.json (portable) and mirrored to localStorage so
// src/app.html can set data-motion before the first paint, like the theme.
// The system setting "reduce motion" always wins, regardless of this choice.
import { api } from "./api";

const CACHE_KEY = "anvil-motion";
const reduced = matchMedia("(prefers-reduced-motion: reduce)");

class MotionState {
  /** User choice in the settings */
  enabled = $state(localStorage.getItem(CACHE_KEY) !== "off");
  #systemReduced = $state(reduced.matches);

  /** Whether anything should move right now: for JS-driven transitions (svelte/transition) */
  active = $derived(this.enabled && !this.#systemReduced);

  /** Duration for a svelte/transition: 0 while animations are off */
  ms(duration: number) {
    return this.active ? duration : 0;
  }

  async init() {
    reduced.addEventListener("change", (e) => (this.#systemReduced = e.matches));
    this.enabled = await api.getPreferences().then((p) => p.animations);
    this.#apply();
  }

  async set(enabled: boolean) {
    this.enabled = enabled;
    this.#apply();
    await api.setAnimations(enabled);
  }

  #apply() {
    if (this.enabled) {
      delete document.documentElement.dataset.motion;
      localStorage.removeItem(CACHE_KEY);
    } else {
      document.documentElement.dataset.motion = "off";
      localStorage.setItem(CACHE_KEY, "off");
    }
  }
}

export const motion = new MotionState();
