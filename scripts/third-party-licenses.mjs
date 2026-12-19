// Collects the licenses of everything compiled into anvil.exe, for the release archive.
// Usage: node scripts/third-party-licenses.mjs <output file>
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const output = process.argv[2];
if (!output) throw new Error("Usage: node scripts/third-party-licenses.mjs <output file>");

const isLicense = (name) => /^(licen[sc]e|copying|copyright|notice|unlicense|ofl)/i.test(name);
const textsIn = (dir) =>
  readdirSync(dir, { withFileTypes: true })
    .filter((e) => e.isFile() && isLicense(e.name))
    .map((e) => readFileSync(join(dir, e.name), "utf8").replace(/\r\n/g, "\n").trim());

/** @type {{ name: string, license: string, url: string, texts: string[] }[]} */
const packages = [];

// Rust crates: only normal dependencies, build tools do not end up in the program
const metadata = JSON.parse(
  execFileSync(
    "cargo",
    ["metadata", "--format-version", "1", "--locked", "--filter-platform", "x86_64-pc-windows-msvc",
      "--manifest-path", join(root, "src-tauri/Cargo.toml")],
    { encoding: "utf8", maxBuffer: 1 << 28 },
  ),
);
const nodes = new Map(metadata.resolve.nodes.map((n) => [n.id, n]));
const used = new Set();
const visit = (id) => {
  if (used.has(id)) return;
  used.add(id);
  for (const dep of nodes.get(id).deps) if (dep.dep_kinds.some((k) => k.kind === null)) visit(dep.pkg);
};
visit(metadata.resolve.root);
for (const p of metadata.packages) {
  if (!used.has(p.id) || p.id === metadata.resolve.root) continue;
  packages.push({
    name: `${p.name} ${p.version}`,
    license: p.license ?? "see license text",
    url: p.repository ?? `https://crates.io/crates/${p.name}`,
    texts: textsIn(dirname(p.manifest_path)),
  });
}

// npm packages: runtime dependencies, plus the framework parts that Vite bundles
const BUNDLED = ["svelte", "@sveltejs/kit", "esm-env", "clsx", "devalue"];
const lock = JSON.parse(readFileSync(join(root, "package-lock.json"), "utf8")).packages;
for (const [path, p] of Object.entries(lock)) {
  const name = path.replace(/^.*node_modules\//, "");
  if (!path || (p.dev && !BUNDLED.includes(name)) || !existsSync(join(root, path))) continue;
  packages.push({
    name: `${name} ${p.version}`,
    license: p.license ?? "see license text",
    url: `https://www.npmjs.com/package/${name}`,
    texts: textsIn(join(root, path)),
  });
}

// Many packages share the same text: print it once with all packages it belongs to
packages.sort((a, b) => a.name.localeCompare(b.name));
const byText = new Map();
for (const p of packages) for (const t of p.texts) byText.set(t, [...(byText.get(t) ?? []), p.name]);

const line = "=".repeat(78);
const text = [
  "Third-party software in Anvil",
  line,
  "",
  "anvil.exe contains the following packages. Their license texts follow below.",
  "",
  ...packages.map((p) => `${p.name}\n    ${p.license}\n    ${p.url}`),
  ...[...byText].flatMap(([t, names]) => ["", line, names.join(", "), line, "", t]),
  "",
].join("\n");
writeFileSync(output, text.replace(/\n/g, "\r\n"));
console.log(`${packages.length} packages, ${byText.size} license texts, without text: ${packages.filter((p) => !p.texts.length).map((p) => p.name).join(", ") || "none"}`);
