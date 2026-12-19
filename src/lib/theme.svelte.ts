// Color scheme: the choice is stored in anvil.json (portable) and additionally
// mirrored to localStorage so src/app.html knows it before the first paint.
import { api, type Theme } from "./api";

const CACHE_KEY = "anvil-theme";
const media = matchMedia("(prefers-color-scheme: light)");

function cached(): Theme {
  const value = localStorage.getItem(CACHE_KEY);
  return value === "light" || value === "dark" ? value : "system";
}

class ThemeState {
  choice = $state<Theme>(cached());
  #systemLight = $state(media.matches);

  /** The scheme actually displayed */
  resolved = $derived<"light" | "dark">(
    this.choice === "system" ? (this.#systemLight ? "light" : "dark") : this.choice,
  );

  async init() {
    media.addEventListener("change", (e) => {
      this.#systemLight = e.matches;
      this.#apply();
    });
    this.choice = await api.getPreferences().then((p) => p.theme);
    this.#apply();
  }

  async set(theme: Theme) {
    this.choice = theme;
    this.#apply();
    await api.setTheme(theme);
  }

  #apply() {
    document.documentElement.dataset.theme = this.resolved;
    if (this.choice === "system") localStorage.removeItem(CACHE_KEY);
    else localStorage.setItem(CACHE_KEY, this.choice);
  }
}

export const theme = new ThemeState();
