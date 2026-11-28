// The "legacy" build also runs on webview versions without the newest features.
import { getDocument, GlobalWorkerOptions, PDFDataRangeTransport, type PDFDocumentProxy } from "pdfjs-dist/legacy/build/pdf.mjs";
import workerUrl from "pdfjs-dist/legacy/build/pdf.worker.min.mjs?url";
import { useEffect, useRef, useState } from "react";

import { BottomBar } from "../components/BottomBar";
import { Button } from "../components/Button";
import { Details } from "../components/Details";
import { fetchRange } from "../lib/fetch";
import type { Backend, Description, Size } from "../services/backend";
import { Fallback } from "./Fallback";

GlobalWorkerOptions.workerSrc = workerUrl;

const MARGIN = 12;
/** The most pixels drawn for one page, to limit memory when zoomed in. */
const MAX_CANVAS_PIXELS = 16_000_000;

/** Fetches only the parts of the file that pdf.js asks for. */
class FileRanges extends PDFDataRangeTransport {
  private readonly controller = new AbortController();

  constructor(
    private readonly url: string,
    length: number,
    private readonly failed: (error: unknown) => void,
  ) {
    super(length, null);
  }

  override requestDataRange(begin: number, end: number) {
    fetchRange(this.url, begin, end, this.controller.signal)
      .then((bytes) => this.onDataRange(begin, bytes))
      .catch((error: unknown) => {
        if (!this.controller.signal.aborted) this.failed(error);
      });
  }

  override abort() {
    this.controller.abort();
  }
}

const asset = (folder: string) => new URL(`/pdfjs/${folder}/`, window.location.href).href;

interface Loaded {
  document: PDFDocumentProxy;
  /** The size of the first page, assumed for pages not yet read. */
  page: Size;
}

export default function PdfPreview(props: {
  item: Description;
  url: string;
  token: string;
  backend: Backend;
  showDetails: boolean;
}) {
  const { item, url, token, backend } = props;
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  /** 1 fits the width of the window. */
  const [zoom, setZoom] = useState(1);
  const [current, setCurrent] = useState(1);
  const [width, setWidth] = useState(0);
  const scroller = useRef<HTMLElement>(null);

  useEffect(() => {
    const damaged = "This PDF could not be displayed. It may be damaged.";
    let left = false;
    const fail = (note: string, error?: unknown) => {
      if (left) return;
      if (error) console.error("cannot show the PDF", error);
      setFailure(note);
    };
    if (!item.sizeBytes) {
      fail("This PDF is empty.");
      return;
    }
    const task = getDocument({
      range: new FileRanges(url, item.sizeBytes, (error) => fail(damaged, error)),
      rangeChunkSize: 256 * 1024,
      disableStream: true,
      disableAutoFetch: true,
      cMapUrl: asset("cmaps"),
      cMapPacked: true,
      // Missing standard fonts come from the computer; only the symbol fonts
      // are taken from the app (see scripts/copy-pdf-assets.mjs).
      useSystemFonts: true,
      standardFontDataUrl: asset("standard_fonts"),
      wasmUrl: asset("wasm"),
      iccUrl: asset("iccs"),
      enableXfa: false,
    });
    task.onPassword = () => {
      fail("This PDF is password protected. Open it with the default app.");
      void task.destroy();
    };
    (async () => {
      const document = await task.promise;
      const first = await document.getPage(1);
      const { width, height } = first.getViewport({ scale: 1 });
      if (left) return;
      setLoaded({ document, page: { width, height } });
      // A tall window for upright pages, a wide one for pages on their side.
      backend.ready(token, { width: height >= width ? 720 : 920, height: 636 });
    })().catch((error: unknown) => fail(damaged, error));
    return () => {
      left = true;
      void task.destroy();
    };
  }, [backend, item.sizeBytes, token, url]);

  useEffect(() => {
    const element = scroller.current;
    if (!element) return;
    const observer = new ResizeObserver(([entry]) => {
      if (entry) setWidth(entry.contentRect.width);
    });
    observer.observe(element);
    const onWheel = (event: WheelEvent) => {
      if (!event.ctrlKey) return;
      event.preventDefault();
      setZoom((value) => clampZoom(value * Math.exp(-event.deltaY * 0.0015)));
    };
    const onScroll = () => {
      const middle = element.scrollTop + element.clientHeight / 2;
      let page = 1;
      for (const child of element.querySelectorAll<HTMLElement>("[data-page]")) {
        if (child.offsetTop > middle) break;
        page = Number(child.dataset.page);
      }
      setCurrent(page);
    };
    element.addEventListener("wheel", onWheel, { passive: false });
    element.addEventListener("scroll", onScroll, { passive: true });
    return () => {
      observer.disconnect();
      element.removeEventListener("wheel", onWheel);
      element.removeEventListener("scroll", onScroll);
    };
  }, [failure]);

  if (failure) return <Fallback item={item} note={failure} token={token} backend={backend} />;

  const fit = loaded && width > 0 ? Math.max(0.1, (width - 2 * MARGIN) / loaded.page.width) : 0;
  const scale = fit * zoom;

  return (
    <>
      <div className="relative flex min-h-0 flex-1 flex-col">
        <main
          ref={scroller}
          data-scroll
          className="relative min-h-0 flex-1 overflow-auto bg-slate-200 dark:bg-black/40"
          style={{ padding: MARGIN }}
        >
          {loaded && scale > 0
            ? Array.from({ length: loaded.document.numPages }, (_, index) => (
                <Page
                  key={index}
                  document={loaded.document}
                  number={index + 1}
                  scale={scale}
                  estimate={loaded.page}
                />
              ))
            : null}
        </main>
        {props.showDetails ? (
          <div className="absolute inset-x-3 bottom-3 rounded-lg border border-black/10 bg-white/90 p-3 backdrop-blur dark:border-white/10 dark:bg-slate-900/90">
            <Details item={item} />
          </div>
        ) : null}
      </div>
      <BottomBar
        onStep={backend.step}
        summary={loaded ? `Page ${current} of ${loaded.document.numPages}` : "Loading…"}
      >
        <span className="mx-1 h-4 w-px bg-black/10 dark:bg-white/10" />
        <Button label="Zoom out" onClick={() => setZoom((value) => clampZoom(value / 1.25))}>
          −
        </Button>
        <Button label="Fit the width" onClick={() => setZoom(1)}>
          <span className="w-10 text-xs tabular-nums">{Math.round(zoom * 100)}%</span>
        </Button>
        <Button label="Zoom in" onClick={() => setZoom((value) => clampZoom(value * 1.25))}>
          +
        </Button>
      </BottomBar>
    </>
  );
}

const clampZoom = (zoom: number) => Math.min(5, Math.max(0.25, zoom));

/** One page, drawn only while it is on or near the screen. */
function Page(props: { document: PDFDocumentProxy; number: number; scale: number; estimate: Size }) {
  const { document: pdf, number, scale } = props;
  const holder = useRef<HTMLDivElement>(null);
  const [near, setNear] = useState(number <= 2);
  const [size, setSize] = useState<Size | null>(null);
  const [broken, setBroken] = useState(false);

  useEffect(() => {
    const element = holder.current;
    if (!element) return;
    const observer = new IntersectionObserver(([entry]) => entry && setNear(entry.isIntersecting), {
      root: element.parentElement,
      rootMargin: "100% 0px",
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const element = holder.current;
    if (!element) return;
    if (!near) {
      element.replaceChildren();
      return;
    }
    let left = false;
    let cancel = () => {};
    (async () => {
      const page = await pdf.getPage(number);
      if (left) return;
      const natural = page.getViewport({ scale: 1 });
      setSize({ width: natural.width, height: natural.height });
      const viewport = page.getViewport({ scale });
      const density = Math.min(
        window.devicePixelRatio || 1,
        Math.sqrt(MAX_CANVAS_PIXELS / (viewport.width * viewport.height)),
      );
      // Drawn aside and swapped in when finished, so zooming does not flash.
      const canvas = window.document.createElement("canvas");
      canvas.width = Math.floor(viewport.width * density);
      canvas.height = Math.floor(viewport.height * density);
      canvas.style.width = "100%";
      canvas.style.height = "100%";
      const task = page.render({ canvas, viewport: page.getViewport({ scale: scale * density }) });
      cancel = () => task.cancel();
      await task.promise;
      if (!left) element.replaceChildren(canvas);
    })().catch((error: unknown) => {
      if (left) return;
      console.error("cannot draw a page", error);
      setBroken(true);
    });
    return () => {
      left = true;
      cancel();
    };
  }, [near, number, pdf, scale]);

  const shape = size ?? props.estimate;
  return (
    <>
      <div
        ref={holder}
        data-page={number}
        className="mx-auto bg-white shadow"
        style={{ width: shape.width * scale, height: shape.height * scale, marginBottom: MARGIN }}
      />
      {broken ? <p className="mb-3 text-center text-xs text-red-600">Page {number} could not be drawn.</p> : null}
    </>
  );
}
