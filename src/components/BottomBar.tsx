import type { ReactNode } from "react";

import { Button } from "./Button";

export function BottomBar(props: { onStep: (forward: boolean) => void; children?: ReactNode; summary: string }) {
  return (
    <footer className="flex h-10 shrink-0 items-center gap-1 border-t border-black/10 px-2 dark:border-white/10">
      <Button label="Previous file (Left arrow)" onClick={() => props.onStep(false)}>
        ‹
      </Button>
      <Button label="Next file (Right arrow)" onClick={() => props.onStep(true)}>
        ›
      </Button>
      {props.children}
      <span className="ml-auto truncate pl-2 text-xs text-slate-500 dark:text-slate-400">{props.summary}</span>
    </footer>
  );
}
