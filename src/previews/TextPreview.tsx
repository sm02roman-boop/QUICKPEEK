import { lazy, Suspense, useEffect, useMemo, useRef, useState } from "react";

import { BottomBar } from "../components/BottomBar";
import { Button } from "../components/Button";
import { Details } from "../components/Details";
import { fetchRange } from "../lib/fetch";
import { formatBytes } from "../lib/format";
import { decodeText, formatJson, parseCsv, splitLines, type Table, TEXT_LIMIT } from "../lib/text";
import type { Backend, Description } from "../services/backend";
import { Fallback } from "./Fallback";
import { LineView } from "./LineView";

const MarkdownView = lazy(() => import("./MarkdownView"));

/** Laying out a longer Markdown file takes noticeably long. */
const MARKDOWN_LIMIT = 300_000;
const MAX_LINES = 100_000;
const WINDOW_SIZE = { width: 860, height: 636 };

type State = { text: string; truncated: boolean } | { failed: true } | null;

export default function TextPreview(props: {
  item: Description;
  url: string;
  token: string;
  backend: Backend;
  showDetails: boolean;
}) {
  const { item, url, token, backend } = props;
  const [state, setState] = useState<State>(null);
  /** Show the file as it is written instead of laid out. */
  const [source, setSource] = useState(false);
  const [fontSize, setFontSize] = useState(13);
  const stage = useRef<HTMLElement>(null);

  useEffect(() => {
    const controller = new AbortController();
    const size = item.sizeBytes ?? 0;
    const end = Math.min(size, TEXT_LIMIT);
    (async () => {
      const bytes = end === 0 ? new Uint8Array() : await fetchRange(url, 0, end, controller.signal);
      const truncated = size > TEXT_LIMIT;
      setState({ text: decodeText(bytes, truncated), truncated });
      backend.ready(token, WINDOW_SIZE);
    })().catch((error: unknown) => {
      if (controller.signal.aborted) return;
      console.error("cannot read the text", error);
      setState({ failed: true });
    });
    return () => controller.abort();
  }, [backend, item.sizeBytes, token, url]);

  useEffect(() => {
    const element = stage.current;
    if (!element) return;
    const onWheel = (event: WheelEvent) => {
      if (!event.ctrlKey) return;
      event.preventDefault();
      setFontSize((size) => Math.min(28, Math.max(9, size - Math.sign(event.deltaY))));
    };
    element.addEventListener("wheel", onWheel, { passive: false });
    return () => element.removeEventListener("wheel", onWheel);
  }, [state]);

  const text = state && "text" in state ? state.text : null;
  const truncated = state !== null && "truncated" in state && state.truncated;
  const content = useMemo(() => {
    if (text === null) return null;
    let table: Table | null = null;
    let formatted: string | null = null;
    if (item.textFormat === "csv") table = parseCsv(text);
    // A cut-off file is no longer valid JSON.
    if (item.textFormat === "json" && !truncated) formatted = formatJson(text);
    const markdown = item.textFormat === "markdown" && text.length <= MARKDOWN_LIMIT;
    return { table, formatted, markdown };
  }, [item.textFormat, text, truncated]);

  const showSource = source || !content || !(content.table || content.formatted || content.markdown);
  const lines = useMemo(() => {
    if (text === null || content === null) return [];
    if (content.formatted && !source) return splitLines(content.formatted);
    return splitLines(text);
  }, [content, source, text]);

  if (state && "failed" in state) {
    return <Fallback item={item} note="This file could not be read." token={token} backend={backend} />;
  }

  const hasViews = content !== null && Boolean(content.table || content.formatted || content.markdown);
  const notes = [
    truncated ? `Showing the first ${formatBytes(TEXT_LIMIT)}` : null,
    showSource && lines.length > MAX_LINES ? `Showing the first ${MAX_LINES.toLocaleString()} lines` : null,
    !showSource && content?.table?.partial ? "The table shows only the first rows and columns" : null,
  ].filter(Boolean);

  let body = null;
  if (content === null) body = null;
  else if (!showSource && content.markdown) {
    body = (
      <div data-scroll className="h-full overflow-auto px-5 py-4" style={{ fontSize: fontSize + 1 }}>
        <Suspense fallback={null}>
          <MarkdownView text={text!} />
        </Suspense>
      </div>
    );
  } else if (!showSource && content.table) {
    const [head = [], ...rest] = content.table.rows;
    body = (
      <div data-scroll className="h-full overflow-auto" style={{ fontSize }}>
        <table className="selectable border-collapse">
          <thead>
            <tr>
              {head.map((cell, column) => (
                <th
                  key={column}
                  className="sticky top-0 border border-black/10 bg-slate-100 px-2 py-1 text-left whitespace-pre dark:border-white/10 dark:bg-slate-800"
                >
                  {cell}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rest.map((row, index) => (
              <tr key={index}>
                {row.map((cell, column) => (
                  <td
                    key={column}
                    className="max-w-xs truncate border border-black/10 px-2 py-0.5 whitespace-pre dark:border-white/10"
                  >
                    {cell}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    );
  } else {
    body = <LineView lines={lines.slice(0, MAX_LINES)} fontSize={fontSize} />;
  }

  return (
    <>
      {notes.length > 0 ? (
        <p className="shrink-0 bg-amber-500/10 px-3 py-1 text-xs text-amber-700 dark:text-amber-400">
          {notes.join(" · ")}
        </p>
      ) : null}
      <main ref={stage} className="relative min-h-0 flex-1">
        {body}
        {props.showDetails ? (
          <div className="absolute inset-x-3 bottom-3 rounded-lg border border-black/10 bg-white/90 p-3 backdrop-blur dark:border-white/10 dark:bg-slate-900/90">
            <Details item={item} />
          </div>
        ) : null}
      </main>
      <BottomBar onStep={backend.step} summary={item.sizeBytes === null ? "" : formatBytes(item.sizeBytes)}>
        {hasViews ? (
          <Button label="Switch between the file's text and its layout" onClick={() => setSource((value) => !value)}>
            <span className="text-xs">{source ? "Show layout" : "Show text"}</span>
          </Button>
        ) : null}
      </BottomBar>
    </>
  );
}
