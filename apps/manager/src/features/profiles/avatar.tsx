import type * as React from "react";
import type { ProfileColor } from "@/shared/api/types";
import { COLOR_MARKS } from "./marks";

/** The profile's first letter on a tile of its colour mark. */
export function Avatar({ name, color }: { name: string; color?: ProfileColor }) {
  const mark = { "--mark": color ? COLOR_MARKS[color] : "var(--lx-blue-400)" } as React.CSSProperties;
  return <span aria-hidden style={mark} className="lx-mark grid size-[30px] shrink-0 place-items-center rounded-[10px] text-[12.5px] font-semibold uppercase">{[...name][0]}</span>;
}
