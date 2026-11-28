import { Button } from "./Button";

export function TitleBar(props: {
  title: string;
  badge?: string;
  onOpen?: () => void;
  onClose: () => void;
}) {
  return (
    <header
      data-tauri-drag-region
      className="flex h-11 shrink-0 items-center gap-2 border-b border-black/10 pr-2 pl-3 dark:border-white/10"
    >
      <h1 data-tauri-drag-region className="min-w-0 flex-1 truncate text-sm font-semibold">
        {props.title}
      </h1>
      {props.badge ? (
        <span className="rounded bg-black/5 px-1.5 py-0.5 text-[11px] font-semibold text-slate-500 dark:bg-white/10 dark:text-slate-400">
          {props.badge}
        </span>
      ) : null}
      {props.onOpen ? (
        <Button label="Open with the default app (O)" onClick={props.onOpen}>
          Open
        </Button>
      ) : null}
      <Button label="Close (Space or Esc)" onClick={props.onClose} danger>
        ✕
      </Button>
    </header>
  );
}
