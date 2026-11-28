/** Sample content for working on the interface in a browser: `?demo=image`. */
import type { Backend, Description, Payload } from "./backend";

const picture = `data:image/svg+xml,${encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="1000"><rect width="1600" height="1000" fill="#2563eb"/><circle cx="1200" cy="260" r="110" fill="#fde68a"/><path d="M0 1000 L520 380 L860 760 L1120 520 L1600 1000 Z" fill="#1e1b4b"/></svg>',
)}`;

const file: Description = {
  name: "ছুটির ছবি 2026.jpg",
  extension: "JPG",
  view: "image",
  mime: "image/jpeg",
  sizeBytes: 2_412_551,
  modifiedMs: Date.UTC(2026, 8, 20, 4, 21),
  createdMs: Date.UTC(2026, 8, 19, 12, 5),
  location: "D:\\Photos\\Cox's Bazar",
  note: null,
  canOpen: true,
};

const samples: Record<string, Payload> = {
  image: { token: "demo", url: picture, content: { type: "item", ...file } },
  broken: { token: "demo", url: "data:image/png;base64,AAAA", content: { type: "item", ...file } },
  file: {
    token: "demo",
    url: null,
    content: {
      type: "item",
      ...file,
      name: "quarterly report.pdf",
      extension: "PDF",
      view: "file",
      note: "PDF previews are not available yet.",
    },
  },
  folder: {
    token: "demo",
    url: null,
    content: { type: "item", ...file, name: "Projects", extension: "", view: "folder", sizeBytes: null },
  },
  welcome: { token: "demo", url: null, content: { type: "welcome", problem: null } },
};

export function demoBackend(query: string): Backend {
  const name = new URLSearchParams(query).get("demo") ?? "welcome";
  const log = (action: string) => () => console.info(`demo: ${action}`);
  return {
    current: async () => samples[name] ?? null,
    subscribe: async () => () => {},
    ready: (_, size) => console.info("demo: ready", size),
    close: log("close"),
    step: (forward) => console.info(`demo: step ${forward}`),
    open: log("open"),
  };
}
