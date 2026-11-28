import { lazy, Suspense, useEffect, useRef, useState } from "react";

import { TitleBar } from "./components/TitleBar";
import { ViewerBoundary } from "./components/ViewerBoundary";
import { Fallback } from "./previews/Fallback";
import { ImagePreview } from "./previews/ImagePreview";
import { InfoCard } from "./previews/InfoCard";
import { MediaPreview } from "./previews/MediaPreview";
import { Welcome } from "./previews/Welcome";
import type { Backend, Payload } from "./services/backend";

// Loaded when first needed, so that start-up stays light.
const PdfPreview = lazy(() => import("./previews/PdfPreview"));
const TextPreview = lazy(() => import("./previews/TextPreview"));

const VIEWERS = { image: ImagePreview, pdf: PdfPreview, text: TextPreview, video: MediaPreview, audio: MediaPreview };

/** How far each key moves a document, given the height of the view. */
const SCROLL: Record<string, (height: number) => number> = {
  ArrowUp: () => -60,
  ArrowDown: () => 60,
  PageUp: (height) => -height * 0.9,
  PageDown: (height) => height * 0.9,
  Home: () => -1e9,
  End: () => 1e9,
};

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
      } else if (event.key in SCROLL) {
        const view = document.querySelector("[data-scroll]");
        if (view) {
          event.preventDefault();
          view.scrollBy({ top: SCROLL[event.key]!(view.clientHeight) });
        }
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
      ) : content.view !== "file" && content.view !== "folder" && payload.url ? (
        <ViewerBoundary
          key={payload.token}
          fallback={
            <Fallback item={content} note="This file could not be displayed." token={payload.token} backend={backend} />
          }
        >
          <Suspense fallback={null}>
            <Viewer
              view={content.view}
              token={payload.token}
              url={payload.url}
              item={content}
              backend={backend}
              showDetails={showDetails}
            />
          </Suspense>
        </ViewerBoundary>
      ) : (
        <InfoCard key={payload.token} token={payload.token} item={content} backend={backend} />
      )}
    </div>
  );
}

function Viewer({ view, ...props }: { view: keyof typeof VIEWERS } & Parameters<typeof ImagePreview>[0]) {
  const Chosen = VIEWERS[view];
  return <Chosen {...props} />;
}
