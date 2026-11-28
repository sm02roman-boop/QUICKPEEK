import { useEffect, useRef, useState } from "react";

/** A very long line is cut, so that one line cannot stall the window. */
const LINE_LIMIT = 2000;
const EXTRA_ROWS = 20;

/** Numbered lines; only those on screen are in the page. */
export function LineView({ lines, fontSize }: { lines: string[]; fontSize: number }) {
  const box = useRef<HTMLDivElement>(null);
  const [view, setView] = useState({ top: 0, height: 800 });
  const rowHeight = Math.round(fontSize * 1.5);

  useEffect(() => {
    const element = box.current;
    if (!element) return;
    const update = () => setView({ top: element.scrollTop, height: element.clientHeight });
    const observer = new ResizeObserver(update);
    observer.observe(element);
    element.addEventListener("scroll", update, { passive: true });
    return () => {
      observer.disconnect();
      element.removeEventListener("scroll", update);
    };
  }, []);

  const first = Math.max(0, Math.floor(view.top / rowHeight) - EXTRA_ROWS);
  const last = Math.min(lines.length, Math.ceil((view.top + view.height) / rowHeight) + EXTRA_ROWS);
  const digits = String(lines.length).length;
  const longest = lines.reduce((most, line) => Math.max(most, Math.min(line.length, LINE_LIMIT)), 0);

  return (
    <div ref={box} data-scroll className="h-full overflow-auto font-mono" style={{ fontSize }}>
      <div
        className="relative"
        style={{ height: lines.length * rowHeight, minWidth: `${longest + digits + 6}ch` }}
      >
        <div className="absolute inset-x-0" style={{ top: first * rowHeight }}>
          {lines.slice(first, last).map((line, offset) => (
            <div key={first + offset} className="flex whitespace-pre" style={{ height: rowHeight }}>
              <span
                aria-hidden
                className="shrink-0 pr-4 pl-2 text-right text-slate-400 dark:text-slate-600"
                style={{ width: `${digits + 4}ch` }}
              >
                {first + offset + 1}
              </span>
              <span className="selectable" style={{ tabSize: 4 }}>
                {line.length > LINE_LIMIT ? `${line.slice(0, LINE_LIMIT)} …` : line}
              </span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
