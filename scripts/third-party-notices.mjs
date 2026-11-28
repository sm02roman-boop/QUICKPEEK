// Writes the licence texts of the code that ships inside QuickPeek: the Rust
// crates linked into the Windows program, the npm packages in the interface and
// the files pdf.js brings along. Run it after `npm ci`.
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const output = join(root, "src-tauri", "THIRD-PARTY-NOTICES.txt");
const LICENCE_FILE = /^(licen[cs]e|copying|notice|unlicense|copyright)/i;

const run = (command, args) =>
  execFileSync(command, args, { cwd: root, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 });

const licenceFiles = (folder) =>
  readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile() && LICENCE_FILE.test(entry.name))
    .map((entry) => join(folder, entry.name))
    .sort();

function rustPackages() {
  const metadata = JSON.parse(
    run("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", "x86_64-pc-windows-msvc"]),
  );
  const packages = new Map(metadata.packages.map((entry) => [entry.id, entry]));
  const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const own = new Set(metadata.workspace_members);

  // Only what is linked into the program: not build tools or test helpers.
  const seen = new Set();
  const queue = [...own];
  while (queue.length > 0) {
    const id = queue.pop();
    if (seen.has(id)) continue;
    seen.add(id);
    for (const dependency of nodes.get(id).deps) {
      if (dependency.dep_kinds.some((kind) => kind.kind === null)) queue.push(dependency.pkg);
    }
  }

  return [...seen]
    .filter((id) => !own.has(id))
    .map((id) => {
      const entry = packages.get(id);
      const folder = dirname(entry.manifest_path);
      return {
        name: `${entry.name} ${entry.version}`,
        licence: entry.license ?? `see ${entry.license_file}`,
        authors: entry.authors.join(", "),
        source: entry.repository,
        files: licenceFiles(folder),
      };
    });
}

function npmPackages() {
  const lock = JSON.parse(readFileSync(join(root, "package-lock.json"), "utf8"));
  return (
    Object.entries(lock.packages)
      // Optional packages here are for running pdf.js in Node; the app has none.
      .filter(([path, entry]) => path && !entry.dev && !entry.optional && !entry.devOptional)
      .map(([path]) => {
        const folder = join(root, path);
        const manifest = JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
        return {
          name: `${manifest.name} ${manifest.version}`,
          licence: manifest.license ?? "not stated",
          authors: typeof manifest.author === "string" ? manifest.author : (manifest.author?.name ?? ""),
          source: manifest.repository?.url ?? manifest.repository,
          files: licenceFiles(folder),
        };
      })
  );
}

function pdfAssets() {
  return ["cmaps", "iccs", "standard_fonts", "wasm"].map((name) => {
    const folder = join(root, "public", "pdfjs", name);
    if (!existsSync(folder)) throw new Error(`missing ${folder}: run "npm run assets" first`);
    return {
      name: `pdf.js ${name}`,
      licence: "see the texts below",
      authors: "",
      source: "https://github.com/mozilla/pdf.js",
      files: licenceFiles(folder),
    };
  });
}

const all = [...rustPackages(), ...npmPackages(), ...pdfAssets()].sort((a, b) => a.name.localeCompare(b.name));

/** Identical texts are printed once, with every package that uses them. */
const texts = new Map();
for (const item of all) {
  for (const file of item.files) {
    const text = readFileSync(file, "utf8").replaceAll("\r\n", "\n").trim();
    const users = texts.get(text) ?? [];
    users.push(`${item.name} (${basename(file)})`);
    texts.set(text, users);
  }
}

const gpl = all.filter((item) => /(^|[^L])GPL/.test(item.licence) && !/ OR /.test(item.licence));
if (gpl.length > 0) throw new Error(`GPL code would ship: ${gpl.map((item) => item.name).join(", ")}`);
if ([...texts.keys()].some((text) => text.includes("LIBERATION FONT SOFTWARE"))) {
  throw new Error("the GPL Liberation fonts would ship");
}

const rule = "=".repeat(78);
const lines = [
  "Third-party software in QuickPeek",
  "",
  "QuickPeek includes the following software. Each part stays under its own",
  "licence. The program also contains the Rust standard library",
  "(MIT or Apache-2.0, https://github.com/rust-lang/rust).",
  "",
  rule,
  "Packages",
  rule,
];
for (const item of all) {
  lines.push(`${item.name} | ${item.licence}`);
  if (item.authors) lines.push(`    Authors: ${item.authors}`);
  if (item.source) lines.push(`    Source: ${item.source}`);
}
lines.push("", rule, "Licence texts", rule);
for (const [text, users] of texts) {
  lines.push("", rule, ...users, rule, "", text);
}
writeFileSync(output, `${lines.join("\n")}\n`);

const without = all.filter((item) => item.files.length === 0);
console.log(`${all.length} packages, ${texts.size} licence texts written to ${output}`);
console.log(`${without.length} packages ship no licence file:`);
for (const item of without) console.log(`  ${item.name} | ${item.licence}`);
