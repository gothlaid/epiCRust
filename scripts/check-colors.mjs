// Fails the build when a colour is hardcoded outside src/theme.
import { readdirSync, readFileSync } from "node:fs";
import { join, relative, sep } from "node:path";

const root = "src";
const literal = /#[0-9a-f]{3,8}\b|\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch)\(/i;

const problems = readdirSync(root, { recursive: true, withFileTypes: true })
  .filter((entry) => entry.isFile() && /\.(tsx?|css)$/.test(entry.name))
  .map((entry) => join(entry.parentPath, entry.name))
  .filter((path) => relative(root, path).split(sep)[0] !== "theme")
  .flatMap((path) =>
    readFileSync(path, "utf8")
      .split("\n")
      .flatMap((line, i) => (literal.test(line) ? [`${path}:${i + 1}: ${line.trim()}`] : [])),
  );

if (problems.length > 0) {
  console.error(`Hardcoded colours, use the theme variables instead:\n${problems.join("\n")}`);
  process.exit(1);
}
