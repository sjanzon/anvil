// File browser and editor state for one project. It lives outside the
// components, so open files and unsaved changes survive switching views.
import { listen } from "@tauri-apps/api/event";
import type { EditorState, Text } from "@codemirror/state";
import { api, FILE_CONFLICT, type FileEntry, type FileFormat, type FilesChanged } from "./api";
import { rig } from "./store.svelte";

export interface Tab {
  path: string;
  name: string;
  dirty: boolean;
  format: FileFormat;
  /** Modification time on disk at the last read or save; null: overwrite without asking */
  modified: number | null;
  /** Changed on disk while there were unsaved changes here */
  external: boolean;
  /** Deleted or moved outside the editor */
  missing: boolean;
  language: string | null;
}

/** A question the editor asks before something unsaved is lost */
export type Prompt =
  | { kind: "close"; path: string }
  | { kind: "leave" }
  | { kind: "quit" }
  | { kind: "conflict"; path: string };

const dirname = (path: string) => (path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : "");
const basename = (path: string) => path.slice(path.lastIndexOf("/") + 1);
export const join = (dir: string, name: string) => (dir ? `${dir}/${name}` : name);
const inside = (path: string, dir: string) => path === dir || path.startsWith(dir + "/");

class FileSession {
  project = $state<string | null>(null);
  /** Contents of every loaded folder, "" is the project folder */
  children = $state<Record<string, FileEntry[]>>({});
  expanded = $state<Record<string, boolean>>({});
  /** Selected entry in the tree (file or folder) */
  selected = $state<string | null>(null);
  tabs = $state<Tab[]>([]);
  active = $state<string | null>(null);
  prompt = $state<Prompt | null>(null);
  cursor = $state({ line: 1, col: 1 });
  vscode = $state(false);

  /** CodeMirror states per tab; not reactive, they change on every keystroke */
  #states = new Map<string, EditorState>();
  /** Text at the last save, to tell whether a tab has changes */
  #saved = new Map<string, Text>();
  #unsaved = false;
  #listening = false;
  /** The tab the editor view currently shows; set by the editor */
  shown: string | null = null;
  /** Called when a tab's state was replaced from outside (reload), so the view shows it */
  onReplace: ((path: string) => void) | null = null;

  get dirtyTabs() {
    return this.tabs.filter((t) => t.dirty);
  }

  get activeTab(): Tab | undefined {
    return this.tabs.find((t) => t.path === this.active);
  }

  state(path: string) {
    return this.#states.get(path);
  }

  async #listen() {
    if (this.#listening) return;
    this.#listening = true;
    api.hasVscode().then((v) => (this.vscode = v)).catch(() => {});
    await listen<FilesChanged>("files-changed", (e) => {
      if (e.payload.project === this.project) this.#changed(e.payload.paths);
    });
    await listen("quit-held", () => {
      if (this.dirtyTabs.length) this.prompt = { kind: "quit" };
      else api.quitApp();
    });
  }

  // -------------------------------------------------------------------------
  // Project

  async open(project: string) {
    await this.#listen();
    if (this.project === project) return;
    this.project = project;
    this.children = {};
    this.expanded = { "": true };
    this.selected = null;
    this.tabs = [];
    this.active = null;
    this.#states.clear();
    this.#saved.clear();
    this.#syncUnsaved();
    await this.load("");
    await api.watchProject(project);
  }

  /** Back to the project list; asks first if something is unsaved */
  leave(force = false) {
    if (!force && this.dirtyTabs.length) {
      this.prompt = { kind: "leave" };
      return false;
    }
    this.project = null;
    this.tabs = [];
    this.active = null;
    this.#states.clear();
    this.#saved.clear();
    this.prompt = null;
    this.#syncUnsaved();
    api.watchProject(null).catch(() => {});
    return true;
  }

  // -------------------------------------------------------------------------
  // Tree

  async load(dir: string) {
    if (!this.project) return;
    try {
      this.children[dir] = await api.listFiles(this.project, dir);
    } catch (error) {
      // Folder is gone: forget it and everything below
      if (dir) this.#forget(dir);
      else rig.notify(String(error));
    }
  }

  async toggle(dir: string) {
    if (this.expanded[dir]) {
      this.expanded[dir] = false;
      return;
    }
    this.expanded[dir] = true;
    if (!this.children[dir]) await this.load(dir);
  }

  async refresh() {
    await Promise.all(Object.keys(this.children).map((dir) => this.load(dir)));
  }

  #forget(dir: string) {
    for (const key of Object.keys(this.children)) if (inside(key, dir)) delete this.children[key];
    for (const key of Object.keys(this.expanded)) if (inside(key, dir)) delete this.expanded[key];
  }

  /** Folder for "new file": the selected folder, or the folder of the selected file */
  get targetDir(): string {
    const sel = this.selected;
    if (sel === null) return "";
    const parent = dirname(sel);
    const isDir = this.children[parent]?.find((e) => e.name === basename(sel))?.dir;
    return isDir ? sel : parent;
  }

  async create(dir: string, name: string, folder: boolean) {
    if (!this.project) return false;
    const path = join(dir, name.trim());
    try {
      await api.createFile(this.project, path, folder);
    } catch (error) {
      rig.notify(String(error));
      return false;
    }
    this.expanded[dir] = true;
    await this.load(dir);
    this.selected = path;
    if (folder) {
      this.expanded[path] = true;
      await this.load(path);
    } else await this.openFile(path);
    return true;
  }

  async rename(from: string, name: string) {
    if (!this.project) return false;
    const to = join(dirname(from), name.trim());
    if (to === from) return true;
    try {
      await api.renameFile(this.project, from, to);
    } catch (error) {
      rig.notify(String(error));
      return false;
    }
    // Open tabs and folder state move along
    const moved = (p: string) => to + p.slice(from.length);
    for (const tab of this.tabs) {
      if (!inside(tab.path, from)) continue;
      const next = moved(tab.path);
      const state = this.#states.get(tab.path);
      const saved = this.#saved.get(tab.path);
      this.#states.delete(tab.path);
      this.#saved.delete(tab.path);
      if (state) this.#states.set(next, state);
      if (saved) this.#saved.set(next, saved);
      if (this.active === tab.path) this.active = next;
      tab.path = next;
      tab.name = basename(next);
    }
    const wasOpen = this.expanded[from];
    this.#forget(from);
    if (wasOpen) this.expanded[to] = true;
    this.selected = to;
    await this.load(dirname(from));
    if (wasOpen) await this.load(to);
    return true;
  }

  async remove(path: string) {
    if (!this.project) return;
    try {
      await api.deleteFile(this.project, path);
    } catch (error) {
      rig.notify(String(error));
      return;
    }
    for (const tab of this.tabs.filter((t) => inside(t.path, path))) this.close(tab.path, true);
    this.#forget(path);
    if (this.selected && inside(this.selected, path)) this.selected = null;
    await this.load(dirname(path));
  }

  // -------------------------------------------------------------------------
  // Tabs

  async openFile(path: string) {
    if (!this.project) return;
    this.selected = path;
    if (this.tabs.some((t) => t.path === path)) {
      this.active = path;
      return;
    }
    const project = this.project;
    try {
      const content = await api.readFile(project, path);
      if (this.project !== project) return;
      const state = await this.#createState(path, content.text);
      if (this.tabs.some((t) => t.path === path)) {
        this.active = path;
        return;
      }
      this.#states.set(path, state);
      this.#saved.set(path, state.doc);
      const { languageFor } = await import("./editor/languages");
      this.tabs.push({
        path,
        name: basename(path),
        dirty: false,
        format: { crlf: content.crlf, bom: content.bom, encoding: content.encoding },
        modified: content.modified,
        external: false,
        missing: false,
        language: languageFor(basename(path))?.label ?? null,
      });
      this.active = path;
    } catch (error) {
      rig.notify(String(error));
    }
  }

  async #createState(path: string, text: string) {
    const { createState } = await import("./editor/setup");
    return createState(basename(path), text, {
      onUpdate: (state) => this.shown && this.update(this.shown, state),
      onSave: () => {
        if (this.shown) this.save(this.shown);
      },
    });
  }

  /** Closes a tab; asks first if it has changes */
  close(path: string, force = false) {
    const tab = this.tabs.find((t) => t.path === path);
    if (!tab) return;
    if (tab.dirty && !force) {
      this.active = path;
      this.prompt = { kind: "close", path };
      return;
    }
    const index = this.tabs.indexOf(tab);
    this.tabs.splice(index, 1);
    this.#states.delete(path);
    this.#saved.delete(path);
    if (this.active === path) this.active = this.tabs[Math.min(index, this.tabs.length - 1)]?.path ?? null;
    if (this.prompt && "path" in this.prompt && this.prompt.path === path) this.prompt = null;
    this.#syncUnsaved();
  }

  /** From the editor's update listener */
  update(path: string, state: EditorState) {
    this.#states.set(path, state);
    const tab = this.tabs.find((t) => t.path === path);
    if (!tab) return;
    const saved = this.#saved.get(path);
    const dirty = !saved || !state.doc.eq(saved);
    if (dirty !== tab.dirty) {
      tab.dirty = dirty;
      this.#syncUnsaved();
    }
    if (path === this.active) {
      const head = state.selection.main.head;
      const line = state.doc.lineAt(head);
      this.cursor = { line: line.number, col: head - line.from + 1 };
    }
  }

  /** Saves a tab. `overwrite` skips the check for changes on disk. */
  async save(path: string, overwrite = false): Promise<boolean> {
    const tab = this.tabs.find((t) => t.path === path);
    const state = this.#states.get(path);
    if (!tab || !state || !this.project) return false;
    const doc = state.doc;
    try {
      tab.modified = await api.writeFile(
        this.project,
        path,
        doc.toString(),
        tab.format,
        overwrite || tab.missing ? null : tab.modified,
      );
    } catch (error) {
      if (String(error) === FILE_CONFLICT) {
        this.active = path;
        this.prompt = { kind: "conflict", path };
      } else rig.notify(String(error));
      return false;
    }
    this.#saved.set(path, doc);
    tab.external = false;
    tab.missing = false;
    // Typed on while saving: still dirty
    tab.dirty = !this.#states.get(path)!.doc.eq(doc);
    this.#syncUnsaved();
    if (this.prompt?.kind === "conflict" && this.prompt.path === path) this.prompt = null;
    return true;
  }

  async saveAll(): Promise<boolean> {
    let ok = true;
    for (const tab of this.dirtyTabs) ok = (await this.save(tab.path)) && ok;
    return ok;
  }

  /** Replaces the tab's content with the file on disk */
  async reload(path: string) {
    const tab = this.tabs.find((t) => t.path === path);
    if (!tab || !this.project) return;
    try {
      const content = await api.readFile(this.project, path);
      const state = await this.#createState(path, content.text);
      this.#states.set(path, state);
      this.#saved.set(path, state.doc);
      Object.assign(tab, {
        dirty: false,
        external: false,
        missing: false,
        modified: content.modified,
        format: { crlf: content.crlf, bom: content.bom, encoding: content.encoding },
      });
      this.#syncUnsaved();
      if (this.prompt && "path" in this.prompt && this.prompt.path === path) this.prompt = null;
      this.onReplace?.(path);
    } catch (error) {
      rig.notify(String(error));
    }
  }

  /** Keep my version: the next save overwrites the file without asking */
  keepMine(path: string) {
    const tab = this.tabs.find((t) => t.path === path);
    if (!tab) return;
    tab.external = false;
    tab.modified = null;
    if (this.prompt?.kind === "conflict") this.prompt = null;
  }

  // -------------------------------------------------------------------------
  // Changes on disk

  async #changed(paths: string[]) {
    if (!this.project) return;
    // Reload loaded folders that contain a changed entry
    const dirs = new Set(paths.map(dirname).filter((d) => this.children[d]));
    // A changed folder may have new entries itself
    for (const p of paths) if (this.children[p]) dirs.add(p);
    await Promise.all([...dirs].map((d) => this.load(d)));

    for (const tab of this.tabs.filter((t) => paths.includes(t.path))) {
      const project = this.project;
      let modified: number;
      try {
        modified = (await api.readFile(project, tab.path)).modified;
      } catch {
        tab.missing = true;
        continue;
      }
      // Our own save, or nothing changed
      if (modified === tab.modified) continue;
      tab.missing = false;
      if (tab.dirty) tab.external = true;
      else await this.reload(tab.path);
    }
  }

  #syncUnsaved() {
    const unsaved = this.tabs.some((t) => t.dirty);
    if (unsaved === this.#unsaved) return;
    this.#unsaved = unsaved;
    api.setUnsaved(unsaved).catch(() => {});
  }
}

export const files = new FileSession();
