import * as React from "react";
import { FolderInput } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import type { Drag } from "./use-drag";

/** Beside the pointer, not under it: the folder below has to be seen. */
const beside = (x: number, y: number) => `translate(${x + 14}px, ${y + 10}px)`;

/** What is dragged, following the pointer: the profile's name or how many there are, and the folder it would go to. */
export function DragGhost({ drag, name }: { drag: Drag; name?: string }) {
  const { t, tp } = useI18n();
  const ghost = React.useRef<HTMLDivElement>(null);
  const { ids, over, at } = drag;
  React.useEffect(() => {
    const follow = ({ clientX, clientY }: PointerEvent) => ghost.current?.style.setProperty("transform", beside(clientX, clientY));
    window.addEventListener("pointermove", follow);
    return () => window.removeEventListener("pointermove", follow);
  }, []);
  const what = ids.length === 1 && name ? name : tp("profiles.count", ids.length);
  return (
    <div ref={ghost} aria-hidden data-testid="drag-ghost" style={{ transform: beside(at.x, at.y) }}
      className={cn("lx-popover pointer-events-none fixed top-0 left-0 z-[70] flex max-w-[280px] items-center gap-2 rounded-full py-2 pr-4 pl-3 text-[13px] font-medium shadow-e4", over !== null && "border-brand-300/70")}>
      <FolderInput className={cn("size-4 shrink-0", over !== null ? "text-brand-200" : "text-text-3")} />
      <span className="truncate">{over === null ? what : `${what} → ${over || t("folders.root")}`}</span>
    </div>
  );
}
