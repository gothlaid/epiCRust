// Builds the installer. Rust writes the paths of source files into the program,
// and they contain the name of the user, so they are cut out here.
import { spawnSync } from "node:child_process";
import { homedir } from "node:os";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";

const project = dirname(dirname(fileURLToPath(import.meta.url)));
const flags = [
  `--remap-path-prefix=${process.env.CARGO_HOME ?? homedir()}=home`,
  `--remap-path-prefix=${homedir()}=home`,
  `--remap-path-prefix=${project}=epicrust`,
];

const cli = fileURLToPath(new URL("../node_modules/@tauri-apps/cli/tauri.js", import.meta.url));
const { status } = spawnSync(process.execPath, [cli, "build", ...process.argv.slice(2)], {
  cwd: project,
  stdio: "inherit",
  // Unlike RUSTFLAGS, allows spaces in paths.
  env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join("\x1f") },
});
process.exit(status ?? 1);
