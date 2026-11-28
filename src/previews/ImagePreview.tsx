import { type PointerEvent, useEffect, useRef, useState } from "react";

import { BottomBar } from "../components/BottomBar";
import { Button } from "../components/Button";
import { Details } from "../components/Details";
import { formatBytes } from "../lib/format";
import { clampScale, fitScale } from "../lib/zoom";
import type { Backend, Description, Size } from "../services/backend";
import { InfoCard } from "./InfoCard";

/** Used for pictures that declare no size of their own, such as some SVG files. */
const UNSIZED: Size = { width: 800, height: 600 };

export function ImagePreview(props: {
  item: Description;
  url: string;
  token: string;
  backend: Backend;
  showDetails: boolean;
}) {
  const { item, url, token, backend } = props;
  const stage = useRef<HTMLElement>(null);
  const [box, setBox] = useState<Size>({ width: 0, height: 0 });
  const [picture, setPicture] = useState<Size | null>(null);
  const [failed, setFailed] = useState(false);
  /** `null` means "fit the window". */
  const [chosen, setChosen] = useState<number | null>(null);
  const [turns, setTurns] = useState(0);
  const [offset, setOffset] = useState({ x: 0, y: 0 });
  const drag = useRef<{ x: number; y: number } | null>(null);

  const fit = picture ? fitScale(box, picture, turns) : 1;
  const scale = chosen ?? fit;

  const reset = () => {
    setChosen(null);
    setOffset({ x: 0, y: 0 });
  };
  const zoom = (factor: number) => setChosen((current) => clampScale((current ?? fit) * factor));

  useEffect(() => {
    const element = stage.current;
    if (!element) return;
    const observer = new ResizeObserver(([entry]) => {
      if (entry) setBox({ width: entry.contentRect.width, height: entry.contentRect.height });
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [failed]);

  // A wheel listener must be non-passive to stop the page from zooming.
  useEffect(() => {
    const element = stage.current;
    if (!element) return;
    const onWheel = (event: WheelEvent) => {
      event.preventDefault();
      const factor = Math.exp(-event.deltaY * 0.0015);
      setChosen((current) => clampScale((current ?? fit) * factor));
    };
    element.addEventListener("wheel", onWheel, { passive: false });
    return () => element.removeEventListener("wheel", onWheel);
  }, [fit, failed]);

  if (failed) {
    const broken: Description = {
      ...item,
      view: "file",
      note: "This image could not be displayed. It may be damaged.",
    };
    return <InfoCard item={broken} token={token} backend={backend} />;
  }

  const startDrag = (event: PointerEvent) => {
    if (event.button !== 0) return;
    drag.current = { x: event.clientX - offset.x, y: event.clientY - offset.y };
    event.currentTarget.setPointerCapture(event.pointerId);
  };
  const moveDrag = (event: PointerEvent) => {
    if (drag.current) setOffset({ x: event.clientX - drag.current.x, y: event.clientY - drag.current.y });
  };
  const endDrag = () => {
    drag.current = null;
  };

  const size = item.sizeBytes === null ? "" : formatBytes(item.sizeBytes);
  const dimensions = picture ? `${picture.width} × ${picture.height}` : "";

  return (
    <>
      <main
        ref={stage}
        className="relative min-h-0 flex-1 cursor-grab touch-none overflow-hidden bg-slate-100 active:cursor-grabbing dark:bg-black/40"
        onPointerDown={startDrag}
        onPointerMove={moveDrag}
        onPointerUp={endDrag}
        onPointerCancel={endDrag}
        onDoubleClick={() => (chosen === null ? setChosen(1) : reset())}
      >
        <img
          src={url}
          alt={item.name}
          draggable={false}
          className="absolute top-1/2 left-1/2 max-w-none"
          style={{
            width: picture ? picture.width * scale : undefined,
            height: picture ? picture.height * scale : undefined,
            opacity: picture ? 1 : 0,
            transform: `translate(-50%, -50%) translate(${offset.x}px, ${offset.y}px) rotate(${turns * 90}deg)`,
          }}
          onLoad={(event) => {
            const { naturalWidth: width, naturalHeight: height } = event.currentTarget;
            const natural = width > 0 && height > 0 ? { width, height } : UNSIZED;
            setPicture(natural);
            backend.ready(token, natural);
          }}
          onError={() => setFailed(true)}
        />
        {props.showDetails ? (
          <div className="absolute inset-x-3 bottom-3 rounded-lg border border-black/10 bg-white/90 p-3 backdrop-blur dark:border-white/10 dark:bg-slate-900/90">
            <Details item={item} />
          </div>
        ) : null}
      </main>
      <BottomBar onStep={backend.step} summary={[dimensions, size].filter(Boolean).join("  ·  ")}>
        <span className="mx-1 h-4 w-px bg-black/10 dark:bg-white/10" />
        <Button label="Zoom out" onClick={() => zoom(1 / 1.25)}>
          −
        </Button>
        <Button label="Fit to window or actual size" onClick={() => (chosen === null ? setChosen(1) : reset())}>
          <span className="w-10 text-xs tabular-nums">{Math.round(scale * 100)}%</span>
        </Button>
        <Button label="Zoom in" onClick={() => zoom(1.25)}>
          +
        </Button>
        <Button
          label="Rotate"
          onClick={() => {
            setTurns((value) => value + 1);
            reset();
          }}
        >
          ⟳
        </Button>
      </BottomBar>
    </>
  );
}
