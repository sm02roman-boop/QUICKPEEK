/** Sample content for working on the interface in a browser: `?demo=image`. */
import clip from "../../tests/fixtures/clip.mp4?url";
import data from "../../tests/fixtures/data.json?url&no-inline";
import notes from "../../tests/fixtures/notes.md?url&no-inline";
import pages from "../../tests/fixtures/pages.pdf?url&no-inline";
import table from "../../tests/fixtures/table.csv?url&no-inline";
import tone from "../../tests/fixtures/tone.wav?url";
import type { Backend, Description, Payload } from "./backend";

const picture = `data:image/svg+xml,${encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="1000"><rect width="1600" height="1000" fill="#2563eb"/><circle cx="1200" cy="260" r="110" fill="#fde68a"/><path d="M0 1000 L520 380 L860 760 L1120 520 L1600 1000 Z" fill="#1e1b4b"/></svg>',
)}`;

const file: Description = {
  name: "ছুটির ছবি 2026.jpg",
  extension: "JPG",
  view: "image",
  mime: "image/jpeg",
  textFormat: null,
  sizeBytes: 2_412_551,
  modifiedMs: Date.UTC(2026, 8, 20, 4, 21),
  createdMs: Date.UTC(2026, 8, 19, 12, 5),
  location: "D:\\Photos\\Cox's Bazar",
  note: null,
  canOpen: true,
};

/** A sample file. Its size is read from the file, as the app knows it. */
async function sample(name: string, url: string, view: Description["view"], textFormat: Description["textFormat"] = null) {
  const sizeBytes = (await (await fetch(url)).arrayBuffer()).byteLength;
  const extension = name.slice(name.lastIndexOf(".") + 1).toUpperCase();
  const content = { type: "item" as const, ...file, name, extension, view, textFormat, sizeBytes };
  return { token: "demo", url, content };
}

const samples: Record<string, () => Payload | Promise<Payload>> = {
  image: () => ({ token: "demo", url: picture, content: { type: "item", ...file } }),
  broken: () => ({ token: "demo", url: "data:image/png;base64,AAAA", content: { type: "item", ...file } }),
  pdf: () => sample("quarterly report.pdf", pages, "pdf"),
  badpdf: () => sample("damaged.pdf", notes, "pdf"),
  markdown: () => sample("notes.md", notes, "text", "markdown"),
  csv: () => sample("table.csv", table, "text", "csv"),
  json: () => sample("data.json", data, "text", "json"),
  video: () => sample("clip.mp4", clip, "video"),
  audio: () => sample("tone.wav", tone, "audio"),
  badvideo: () => sample("damaged.mp4", notes, "video"),
  file: () => ({
    token: "demo",
    url: null,
    content: {
      type: "item",
      ...file,
      name: "old camera clip.avi",
      extension: "AVI",
      view: "file",
      note: "This video format cannot be played here. Open it with the default app.",
    },
  }),
  folder: () => ({
    token: "demo",
    url: null,
    content: { type: "item", ...file, name: "Projects", extension: "", view: "folder", sizeBytes: null },
  }),
  welcome: () => ({ token: "demo", url: null, content: { type: "welcome", problem: null } }),
};

export function demoBackend(query: string): Backend {
  const name = new URLSearchParams(query).get("demo") ?? "welcome";
  const log = (action: string) => () => console.info(`demo: ${action}`);
  return {
    current: async () => (await samples[name]?.()) ?? null,
    subscribe: async () => () => {},
    ready: (_, size) => console.info("demo: ready", JSON.stringify(size ?? null)),
    close: log("close"),
    step: (forward) => console.info(`demo: step ${forward}`),
    open: log("open"),
  };
}
