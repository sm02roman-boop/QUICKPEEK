import { useEffect, useRef, useState } from "react";

import { BottomBar } from "../components/BottomBar";
import { Details } from "../components/Details";
import { formatBytes, formatDuration } from "../lib/format";
import type { Backend, Description } from "../services/backend";
import { Fallback } from "./Fallback";

const AUDIO_WINDOW = { width: 520, height: 300 };

/** Video and audio, with the webview's own player. */
export function MediaPreview(props: {
  item: Description;
  url: string;
  token: string;
  backend: Backend;
  showDetails: boolean;
}) {
  const { item, url, token, backend } = props;
  const video = item.view === "video";
  const player = useRef<HTMLVideoElement>(null);
  const [failed, setFailed] = useState(false);
  const [facts, setFacts] = useState("");

  useEffect(() => {
    const element = player.current;
    if (!element) return;
    element.src = url;
    // If sound may not start by itself, the controls remain.
    element.play().catch((error: unknown) => console.info("playback did not start", error));
    return () => {
      // Stops the sound and lets go of the file as soon as the preview changes.
      element.pause();
      element.removeAttribute("src");
      element.load();
    };
  }, [url, failed]);

  if (failed) {
    const kind = video ? "video" : "audio file";
    return (
      <Fallback
        item={item}
        note={`This ${kind} cannot be played here. Its format may not be supported; open it with the default app.`}
        token={token}
        backend={backend}
      />
    );
  }

  const loaded = (element: HTMLVideoElement) => {
    const { videoWidth: width, videoHeight: height, duration } = element;
    // Sound without a picture means the picture's format is not supported.
    if (video && (width === 0 || height === 0)) return setFailed(true);
    setFacts(
      [video ? `${width} × ${height}` : "", Number.isFinite(duration) ? formatDuration(duration) : ""]
        .filter(Boolean)
        .join("  ·  "),
    );
    backend.ready(token, video ? { width, height } : AUDIO_WINDOW);
  };

  const common = {
    ref: player,
    controls: true,
    controlsList: "nodownload nofullscreen noremoteplayback",
    disablePictureInPicture: true,
    playsInline: true,
    onLoadedMetadata: (event: { currentTarget: HTMLVideoElement }) => loaded(event.currentTarget),
    onError: () => {
      // Removing the source on the way out is not a failure.
      if (player.current?.getAttribute("src")) setFailed(true);
    },
  };

  const size = item.sizeBytes === null ? "" : formatBytes(item.sizeBytes);

  return (
    <>
      <main
        className={`relative flex min-h-0 flex-1 flex-col items-center justify-center overflow-hidden ${
          video ? "bg-black" : "gap-3 p-4"
        }`}
      >
        {video ? (
          <video {...common} className="h-full w-full" />
        ) : (
          <>
            <div aria-hidden className="text-6xl">
              🎵
            </div>
            <p className="selectable max-w-full truncate text-sm font-semibold">{item.name}</p>
            {/* A video element plays sound as well, which keeps one code path. */}
            <video {...common} className="h-14 w-full max-w-md" />
          </>
        )}
        {props.showDetails ? (
          <div className="absolute inset-x-3 top-3 rounded-lg border border-black/10 bg-white/90 p-3 backdrop-blur dark:border-white/10 dark:bg-slate-900/90">
            <Details item={item} />
          </div>
        ) : null}
      </main>
      <BottomBar onStep={backend.step} summary={[facts, size].filter(Boolean).join("  ·  ")} />
    </>
  );
}
