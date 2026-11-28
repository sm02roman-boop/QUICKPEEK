import { useEffect, useRef, useState } from "react";

import { TitleBar } from "./components/TitleBar";
import { ImagePreview } from "./previews/ImagePreview";
import { InfoCard } from "./previews/InfoCard";
import { Welcome } from "./previews/Welcome";
import type { Backend, Payload } from "./services/backend";

export function App({ backend }: { backend: Backend }) {
  const [payload, setPayload] = useState<Payload | null>(null);
  const [showDetails, setShowDetails] = useState(false);

  useEffect(() => {
    let stop: (() => void) | undefined;
    let left = false;
    let received = false;
    (async () => {
      stop = await backend.subscribe((next) => {
        received = true;
        setPayload(next);
      });
      if (left) return stop();
      // Content sent before we were listening.
      const current = await backend.current();
      if (!left && !received) setPayload(current);
    })().catch((error: unknown) => console.error("QuickPeek could not start", error));
    return () => {
      left = true;
      stop?.();
    };
  }, [backend]);

  const content = payload?.content;
  const canOpen = content?.type === "item" && content.canOpen;
  const spaceDown = useRef(false);

  // Keys reach this page only when the preview window itself has the keyboard.
  useEffect(() => {
    const plain = (event: KeyboardEvent) => !event.ctrlKey && !event.altKey && !event.metaKey;
    const onDown = (event: KeyboardEvent) => {
      if (!plain(event)) return;
      if (event.key === " ") {
        event.preventDefault();
        spaceDown.current = true;
      } else if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
        event.preventDefault();
        backend.step(event.key === "ArrowRight");
      }
    };
    // Closing on release keeps the held key from reaching Explorer afterwards.
    const onUp = (event: KeyboardEvent) => {
      if (!plain(event)) return;
      if (event.key === " " && spaceDown.current) {
        spaceDown.current = false;
        backend.close();
      } else if (event.key === "Escape") {
        backend.close();
      } else if (event.key.toLowerCase() === "o" && canOpen) {
        backend.open();
      } else if (event.key.toLowerCase() === "i") {
        setShowDetails((value) => !value);
      }
    };
    window.addEventListener("keydown", onDown);
    window.addEventListener("keyup", onUp);
    return () => {
      window.removeEventListener("keydown", onDown);
      window.removeEventListener("keyup", onUp);
    };
  }, [backend, canOpen]);

  return (
    <div
      className="flex h-full flex-col bg-white text-slate-900 dark:bg-slate-900 dark:text-slate-100"
      onContextMenu={(event) => event.preventDefault()}
    >
      <TitleBar
        title={content?.type === "item" ? content.name : "QuickPeek"}
        badge={content?.type === "item" ? content.extension || undefined : undefined}
        onOpen={canOpen ? backend.open : undefined}
        onClose={backend.close}
      />
      {payload === null || content === undefined ? null : content.type === "welcome" ? (
        <Welcome key={payload.token} token={payload.token} problem={content.problem} backend={backend} />
      ) : content.view === "image" && payload.url ? (
        <ImagePreview
          key={payload.token}
          token={payload.token}
          url={payload.url}
          item={content}
          backend={backend}
          showDetails={showDetails}
        />
      ) : (
        <InfoCard key={payload.token} token={payload.token} item={content} backend={backend} />
      )}
    </div>
  );
}
