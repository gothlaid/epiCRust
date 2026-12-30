// Downloads the legendary release that is bundled with the app.
// To update it, change the version and copy the SHA-256 sums from the release.
import { createHash } from "node:crypto";
import { chmod, mkdir, readFile, rename, writeFile } from "node:fs/promises";

const VERSION = "0.21.1";
const FILES = {
  "win32-x64": {
    asset: "legendary_windows_x64.exe",
    target: "x86_64-pc-windows-msvc.exe",
    sha256: "6be77857dc0a6dd33ea7442ce8b5291944ec6da53757f81ca95b57ce794baf5b",
  },
  "win32-arm64": {
    asset: "legendary_windows_arm64.exe",
    target: "aarch64-pc-windows-msvc.exe",
    sha256: "5ca178d75713cb92ee24daa5df1905c75f05b8b403383669ca7aa32a5809fba3",
  },
  "darwin-x64": {
    asset: "legendary_macOS_x64",
    target: "x86_64-apple-darwin",
    sha256: "3dfab50277284b5bb0104f8710e4ff1d9ff00c992e44f5843fd0c977c5cc99c4",
  },
  "darwin-arm64": {
    asset: "legendary_macOS_arm64",
    target: "aarch64-apple-darwin",
    sha256: "d87978321dba9cb731fab40c72f0a30bed55baca8b5341ab21024c5733cd837e",
  },
  "linux-x64": {
    asset: "legendary_linux_x64",
    target: "x86_64-unknown-linux-gnu",
    sha256: "dbed33bbe96031e65858233e4badf0a1d401bb6cb0cc995d1237cf3a0c826a45",
  },
  "linux-arm64": {
    asset: "legendary_linux_arm64",
    target: "aarch64-unknown-linux-gnu",
    sha256: "e901cb52ada10d5cef6ffb2a0985099958124457bfb455a571023d1e042143d9",
  },
};

const platform = `${process.platform}-${process.arch}`;
const file = FILES[platform];
if (!file) throw new Error(`legendary has no build for ${platform}`);

const folder = new URL("../src-tauri/binaries/", import.meta.url);
const path = new URL(`legendary-${file.target}`, folder);
const matches = (bytes) => createHash("sha256").update(bytes).digest("hex") === file.sha256;

const existing = await readFile(path).catch(() => null);
if (!existing || !matches(existing)) {
  const url = `https://github.com/legendary-gl/legendary/releases/download/${VERSION}/${file.asset}`;
  console.log(`Downloading ${url}`);
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Download failed: HTTP ${response.status}`);
  const bytes = Buffer.from(await response.arrayBuffer());
  if (!matches(bytes)) throw new Error("legendary: the SHA-256 sum does not match");

  await mkdir(folder, { recursive: true });
  const temporary = new URL(`${path.href}.tmp`);
  await writeFile(temporary, bytes);
  await chmod(temporary, 0o755);
  await rename(temporary, path);
}
