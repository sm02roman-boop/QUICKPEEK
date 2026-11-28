import type { ReactNode } from "react";

export function Button(props: { label: string; onClick: () => void; children: ReactNode; danger?: boolean }) {
  return (
    <button
      type="button"
      title={props.label}
      aria-label={props.label}
      // Buttons never take the keyboard, so Space keeps closing the preview.
      onMouseDown={(event) => event.preventDefault()}
      onClick={props.onClick}
      className={`flex h-7 min-w-7 items-center justify-center rounded-md px-2 text-sm text-slate-600 transition-colors dark:text-slate-300 ${
        props.danger
          ? "hover:bg-red-600 hover:text-white dark:hover:text-white"
          : "hover:bg-black/10 dark:hover:bg-white/10"
      }`}
    >
      {props.children}
    </button>
  );
}
