// Collects the licences of the libraries built into the app. They ship with the installer.
import { execFileSync } from "node:child_process";
import { copyFile, readFile, readdir, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const project = dirname(dirname(fileURLToPath(import.meta.url)));
const output = join(project, "src-tauri", "licenses");
const local = (name) => join(project, "scripts", "licenses", name);

// These packages do not contain a licence file. The texts come from their repositories.
const missing = {
  "alloc-stdlib": { crate: "alloc-no-stdlib" },
  selectors: { crate: "cssparser" },
  "webview2-com": { file: "webview2-rs.txt" },
  "webview2-com-macros": { file: "webview2-rs.txt" },
  "webview2-com-sys": { file: "webview2-rs.txt" },
};

const run = (program, args) =>
  execFileSync(program, args, {
    cwd: join(project, "src-tauri"),
    encoding: "utf8",
    maxBuffer: 1 << 28,
  });

async function licenseFiles(folder) {
  const names = await readdir(folder, { withFileTypes: true });
  return names
    .filter((entry) => entry.isFile() && /^(licen[cs]e|copying|unlicense|notice)/i.test(entry.name))
    .map((entry) => join(folder, entry.name))
    .sort();
}

async function crates() {
  const host = /^host: (.+)$/m.exec(run("rustc", ["-vV"]))[1];
  const metadata = JSON.parse(
    run("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", host]),
  );
  const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const used = new Set();
  const queue = [metadata.resolve.root];
  while (queue.length > 0) {
    const id = queue.pop();
    if (used.has(id)) continue;
    used.add(id);
    for (const dep of nodes.get(id).deps) {
      if (dep.dep_kinds.some(({ kind }) => kind === null)) queue.push(dep.pkg);
    }
  }

  const packages = metadata.packages.filter(({ id, source }) => used.has(id) && source);
  const filesOf = (item) => licenseFiles(dirname(item.manifest_path));
  return Promise.all(
    packages.map(async (item) => {
      let files = await filesOf(item);
      const other = missing[item.name];
      if (files.length === 0 && other?.file) files = [local(other.file)];
      if (files.length === 0 && other?.crate) {
        files = await filesOf(packages.find(({ name }) => name === other.crate));
      }
      return { ...item, files };
    }),
  );
}

async function npmPackages() {
  const { dependencies } = JSON.parse(await readFile(join(project, "package.json"), "utf8"));
  // Its styles become part of the interface.
  const queue = [...Object.keys(dependencies), "tailwindcss"];
  const found = new Map();
  while (queue.length > 0) {
    const name = queue.pop();
    if (found.has(name)) continue;
    const folder = join(project, "node_modules", name);
    const item = JSON.parse(await readFile(join(folder, "package.json"), "utf8"));
    const repository = item.repository?.url ?? item.repository ?? item.homepage;
    found.set(name, { ...item, repository, files: await licenseFiles(folder) });
    queue.push(...Object.keys(item.dependencies ?? {}));
  }
  return [...found.values()];
}

const libraries = [...(await crates()), ...(await npmPackages())];
if (process.platform === "win32") {
  libraries.push({
    name: "Microsoft WebView2 SDK",
    license: "BSD-3-Clause",
    repository: "https://www.nuget.org/packages/Microsoft.Web.WebView2",
    files: [local("webview2-sdk.txt")],
  });
}
libraries.push({
  name: "Rust standard library",
  license: "MIT OR Apache-2.0",
  repository: "https://github.com/rust-lang/rust",
  files: [local("rust-std.txt")],
});

const without = libraries.filter(({ files }) => files.length === 0).map(({ name }) => name);
if (without.length > 0) throw new Error(`No licence text for: ${without.join(", ")}`);

const label = ({ name, version }) => [name, version].filter(Boolean).join(" ");
const byName = (a, b) => label(a).localeCompare(label(b), "en");
libraries.sort(byName);

const texts = new Map();
for (const library of libraries) {
  for (const file of library.files) {
    const text = (await readFile(file, "utf8")).replace(/\r\n?/g, "\n").trim();
    const key = text.replace(/\s+/g, " ");
    if (!texts.has(key)) texts.set(key, { text, users: new Set() });
    texts.get(key).users.add(label(library));
  }
}

const line = "=".repeat(80);
const list = libraries.map(
  (item) => `${label(item)}\n  ${item.license}\n  ${item.repository ?? item.homepage ?? ""}`,
);
const body = [...texts.values()].map(
  ({ text, users }) => `${line}\n${[...users].join(", ")}\n${line}\n\n${text}`,
);
const result = [
  "epiCRust contains these libraries. Their source code is at the addresses below,",
  "their licences follow the list. legendary is a separate program with its own file.",
  "",
  ...list,
  "",
  ...body,
  "",
].join("\n");

const path = join(output, "third-party.txt");
if ((await readFile(path, "utf8").catch(() => null)) !== result) await writeFile(path, result);
await copyFile(join(project, "LICENSE"), join(output, "epiCRust-GPL-3.0.txt"));
console.log(`Licences: ${libraries.length} libraries, ${texts.size} texts`);
