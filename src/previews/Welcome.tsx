import { useEffect } from "react";

import { version } from "../../package.json";
import type { Backend } from "../services/backend";

const Key = ({ children }: { children: string }) => (
  <kbd className="rounded border border-black/20 bg-black/5 px-1.5 py-0.5 font-sans text-xs font-semibold dark:border-white/20 dark:bg-white/10">
    {children}
  </kbd>
);

export function Welcome({ problem, token, backend }: { problem: string | null; token: string; backend: Backend }) {
  useEffect(() => backend.ready(token), [backend, token]);

  return (
    <main className="appear flex min-h-0 flex-1 flex-col items-center justify-center gap-4 overflow-auto p-6 text-center">
      <p className="text-3xl font-extrabold tracking-tight">
        Quick
        <span className="bg-gradient-to-r from-sky-500 to-violet-500 bg-clip-text text-transparent">Peek</span>
      </p>
      {problem ? (
        <p className="rounded-lg bg-red-500/10 px-3 py-2 text-sm text-red-600 dark:text-red-400">{problem}</p>
      ) : (
        <p className="text-sm text-emerald-600 dark:text-emerald-400">Running in the system tray</p>
      )}
      <ol className="space-y-2 text-sm">
        <li>Select a picture in File Explorer</li>
        <li>
          Press <Key>Space</Key> to preview it
        </li>
        <li>
          <Key>←</Key> <Key>→</Key> for the next file, <Key>Esc</Key> to close
        </li>
      </ol>
      <p className="max-w-xs text-xs text-slate-500 dark:text-slate-400">
        Early version: pictures only. PDF, text, video and audio previews are not available yet.
      </p>
      <p className="mt-2 text-sm font-semibold">Made with Love ❤️ by Roman</p>
      <p className="text-[11px] text-slate-500 dark:text-slate-400">Version {version} · No licence chosen yet</p>
    </main>
  );
}
