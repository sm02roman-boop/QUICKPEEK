// Copies the files pdf.js loads while reading a PDF (character maps, fallback
// fonts and image decoders, with their licences) into the app's own assets.
// The scripting engine (quickjs) is left out: PDF scripts are never run.
import { cpSync, mkdirSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const from = join(root, "node_modules", "pdfjs-dist");
const to = join(root, "public", "pdfjs");

rmSync(to, { recursive: true, force: true });
mkdirSync(to, { recursive: true });
for (const folder of ["cmaps", "iccs", "standard_fonts", "wasm"]) {
  cpSync(join(from, folder), join(to, folder), {
    recursive: true,
    filter: (path) => !path.toLowerCase().includes("quickjs"),
  });
}
cpSync(join(from, "LICENSE"), join(to, "LICENSE"));
