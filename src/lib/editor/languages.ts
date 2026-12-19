// Syntax highlighting per file type. Languages load on demand, so the editor
// only pulls in what is actually opened.
import type { Extension } from "@codemirror/state";
import { StreamLanguage, type StringStream } from "@codemirror/language";

export interface Language {
  /** Shown in the status bar */
  label: string;
  load: () => Promise<Extension>;
}

const legacy = async (mode: Promise<{ [key: string]: unknown }>, name: string) =>
  StreamLanguage.define((await mode)[name] as Parameters<typeof StreamLanguage.define>[0]);

/** Apache config (.htaccess, httpd.conf): directives, sections, flags, variables */
const apacheMode = {
  name: "apache",
  startState: () => ({ lineStart: true }),
  token(stream: StringStream, state: { lineStart: boolean }) {
    if (stream.sol()) state.lineStart = true;
    if (stream.eatSpace()) return null;
    if (state.lineStart && stream.peek() === "#") {
      stream.skipToEnd();
      return "comment";
    }
    if (stream.match(/^<\/?[\w]+/)) {
      state.lineStart = false;
      return "tagName";
    }
    if (stream.eat(">")) return "tagName";
    if (state.lineStart && stream.match(/^[A-Za-z][\w]*/)) {
      state.lineStart = false;
      return "keyword";
    }
    state.lineStart = false;
    if (stream.match(/^"(?:[^"\\]|\\.)*"?/)) return "string";
    if (stream.match(/^%\{[^}]*\}?/) || stream.match(/^\$\d/)) return "variableName.special";
    if (stream.match(/^\[[^\]\s]*\]?/)) return "atom";
    if (stream.match(/^(?:on|off)\b/i)) return "bool";
    if (stream.match(/^\d+\b/)) return "number";
    stream.next();
    return null;
  },
};

const php: Language = { label: "PHP", load: async () => (await import("@codemirror/lang-php")).php() };
const html: Language = { label: "HTML", load: async () => (await import("@codemirror/lang-html")).html() };
const css: Language = { label: "CSS", load: async () => (await import("@codemirror/lang-css")).css() };
const js: Language = {
  label: "JavaScript",
  load: async () => (await import("@codemirror/lang-javascript")).javascript({ jsx: true }),
};
const ts: Language = {
  label: "TypeScript",
  load: async () => (await import("@codemirror/lang-javascript")).javascript({ typescript: true, jsx: true }),
};
const json: Language = { label: "JSON", load: async () => (await import("@codemirror/lang-json")).json() };
const sql: Language = {
  label: "SQL",
  load: async () => {
    const m = await import("@codemirror/lang-sql");
    return m.sql({ dialect: m.MariaSQL });
  },
};
const markdown: Language = {
  label: "Markdown",
  load: async () => (await import("@codemirror/lang-markdown")).markdown(),
};
const xml: Language = { label: "XML", load: async () => (await import("@codemirror/lang-xml")).xml() };
const yaml: Language = { label: "YAML", load: async () => (await import("@codemirror/lang-yaml")).yaml() };
const ini: Language = {
  label: "INI",
  load: () => legacy(import("@codemirror/legacy-modes/mode/properties"), "properties"),
};
const shell: Language = {
  label: "Shell",
  load: () => legacy(import("@codemirror/legacy-modes/mode/shell"), "shell"),
};
const toml: Language = {
  label: "TOML",
  load: () => legacy(import("@codemirror/legacy-modes/mode/toml"), "toml"),
};
const dockerfile: Language = {
  label: "Dockerfile",
  load: () => legacy(import("@codemirror/legacy-modes/mode/dockerfile"), "dockerFile"),
};
const apache: Language = { label: "Apache", load: async () => StreamLanguage.define(apacheMode) };

const BY_EXTENSION: Record<string, Language> = {
  php,
  phtml: php,
  inc: php,
  html,
  htm: html,
  twig: html,
  vue: html,
  svelte: html,
  css,
  scss: css,
  less: css,
  js,
  mjs: js,
  cjs: js,
  jsx: js,
  ts,
  mts: ts,
  tsx: ts,
  json,
  lock: json,
  map: json,
  webmanifest: json,
  sql,
  md: markdown,
  markdown,
  xml,
  svg: xml,
  xsd: xml,
  xsl: xml,
  yml: yaml,
  yaml,
  ini,
  env: ini,
  properties: ini,
  cfg: ini,
  conf: apache,
  htaccess: apache,
  sh: shell,
  bash: shell,
  toml,
};

const BY_NAME: Record<string, Language> = {
  ".htaccess": apache,
  ".htpasswd": ini,
  dockerfile,
  ".gitignore": ini,
  ".editorconfig": ini,
};

export function languageFor(fileName: string): Language | null {
  const name = fileName.toLowerCase();
  if (name.endsWith(".blade.php")) return html;
  if (BY_NAME[name]) return BY_NAME[name];
  if (name.startsWith(".env")) return ini;
  const dot = name.lastIndexOf(".");
  return dot >= 0 ? (BY_EXTENSION[name.slice(dot + 1)] ?? null) : null;
}
