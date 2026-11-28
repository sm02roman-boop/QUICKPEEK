import { formatBytes, formatDate } from "../lib/format";
import type { Description } from "../services/backend";

export function Details({ item }: { item: Description }) {
  const rows: [string, string | null][] = [
    ["Type", item.view === "folder" ? "Folder" : item.extension ? `${item.extension} file` : "File"],
    ["Size", item.sizeBytes === null ? null : formatBytes(item.sizeBytes)],
    ["Modified", item.modifiedMs === null ? null : formatDate(item.modifiedMs)],
    ["Created", item.createdMs === null ? null : formatDate(item.createdMs)],
    ["Location", item.location || null],
  ];
  return (
    <dl className="selectable grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-left text-xs">
      {rows.map(([label, value]) =>
        value === null ? null : (
          <div key={label} className="contents">
            <dt className="text-slate-500 dark:text-slate-400">{label}</dt>
            <dd className="min-w-0 break-all">{value}</dd>
          </div>
        ),
      )}
    </dl>
  );
}
