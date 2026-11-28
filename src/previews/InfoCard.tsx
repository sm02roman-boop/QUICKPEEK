import { useEffect } from "react";

import { BottomBar } from "../components/BottomBar";
import { Details } from "../components/Details";
import type { Backend, Description } from "../services/backend";

export function InfoCard({ item, token, backend }: { item: Description; token: string; backend: Backend }) {
  useEffect(() => backend.ready(token), [backend, token]);

  return (
    <>
      <main className="appear flex min-h-0 flex-1 flex-col items-center justify-center gap-3 overflow-auto p-6 text-center">
        <div aria-hidden className="text-6xl">
          {item.view === "folder" ? "📁" : "📄"}
        </div>
        <p className="selectable max-w-full text-lg font-semibold break-all">{item.name}</p>
        {item.note ? <p className="text-sm text-amber-600 dark:text-amber-400">{item.note}</p> : null}
        <Details item={item} />
      </main>
      <BottomBar onStep={backend.step} summary={item.view === "folder" ? "Folder" : item.extension} />
    </>
  );
}
