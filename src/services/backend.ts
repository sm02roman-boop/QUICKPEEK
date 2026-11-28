import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

/** Mirrors `qp_core::preview::Description`. */
export interface Description {
  name: string;
  extension: string;
  view: "image" | "pdf" | "text" | "video" | "audio" | "file" | "folder";
  mime: string | null;
  textFormat: "plain" | "markdown" | "json" | "xml" | "csv" | "log" | "code" | null;
  sizeBytes: number | null;
  modifiedMs: number | null;
  createdMs: number | null;
  location: string;
  note: string | null;
  canOpen: boolean;
}

export type Content =
  | ({ type: "item" } & Description)
  | { type: "welcome"; problem: string | null };

export interface Payload {
  token: string;
  content: Content;
  url: string | null;
}

export interface Size {
  width: number;
  height: number;
}

export interface Backend {
  /** The content at the time the interface loaded. */
  current(): Promise<Payload | null>;
  /** Calls `handler` for new content; `null` means the preview closed. */
  subscribe(handler: (payload: Payload | null) => void): Promise<() => void>;
  /** The content is loaded, so the window can be sized and shown. */
  ready(token: string, size?: Size): void;
  close(): void;
  step(forward: boolean): void;
  open(): void;
}

function report(error: unknown) {
  console.error("QuickPeek request failed", error);
}

const tauri: Backend = {
  current: () => invoke<Payload | null>("current_preview"),
  subscribe: (handler) =>
    listen<Payload | null>("preview", (event) => handler(event.payload)),
  ready: (token, size) => {
    invoke("preview_ready", { token, width: size?.width, height: size?.height }).catch(report);
  },
  close: () => void invoke("close_preview").catch(report),
  step: (forward) => void invoke("step", { forward }).catch(report),
  open: () => void invoke("open_current").catch(report),
};

export async function loadBackend(): Promise<Backend> {
  // In a plain browser during development, show sample content instead.
  // Release builds do not contain this branch.
  if (import.meta.env.DEV && !isTauri()) {
    return (await import("./demo")).demoBackend(window.location.search);
  }
  return tauri;
}
