import * as React from "react";
import { Tabs as Primitive } from "radix-ui";
import { cn } from "@/shared/lib/cn";
import { useGlide } from "./glide";
import { PILL } from "./segmented";

export interface Tab {
  value: string;
  label: string;
  icon: React.ComponentType;
  /** How many things are behind the tab. */
  count?: number;
}

interface TabsProps extends Omit<Primitive.TabsProps, "value" | "defaultValue" | "onValueChange"> {
  tabs: Tab[];
  value: string;
  onValue: (value: string) => void;
}

/** The parts of an editor: a track with their icons and names over the panel of the chosen one (`TabPanel`). The icons
 * step aside where the names need the room. */
export function Tabs({ tabs, value, onValue, className, children, ...props }: TabsProps) {
  const { group, mark } = useGlide<HTMLDivElement>(value);
  return (
    <Primitive.Root value={value} onValueChange={onValue} className={cn("@container flex min-h-0 min-w-0 flex-col", className)} {...props}>
      <Primitive.List ref={group} className="lx-well flex shrink-0 gap-0.5 rounded-full p-[3px]">
        {tabs.map(({ value: tab, label, icon: Icon, count }) => (
          <Primitive.Trigger key={tab} value={tab}
            className="relative flex h-8 flex-auto cursor-pointer items-center justify-center rounded-full px-2.5 text-[13px] font-medium whitespace-nowrap text-text-2 outline-none transition-colors duration-100 hover:bg-white/[0.07] hover:text-foreground focus-visible:shadow-glow data-[state=active]:text-white">
            {tab === value && <span ref={mark} aria-hidden className={PILL} />}
            <span className="relative flex items-center gap-1.5 [&_svg]:size-4 [&_svg]:shrink-0">
              <span className="hidden @min-[620px]:contents"><Icon /></span>
              {label}
              {!!count && <span className="rounded-full bg-white/20 px-1.5 text-[11px] leading-4 font-semibold tabular-nums">{count}</span>}
            </span>
          </Primitive.Trigger>
        ))}
      </Primitive.List>
      {children}
    </Primitive.Root>
  );
}

export function TabPanel({ className, ...props }: Primitive.TabsContentProps) {
  return <Primitive.Content className={cn("lx-fade-ends -mx-1 min-h-0 flex-1 overflow-y-auto px-1 pt-5 pb-5 focus:outline-none", className)} {...props} />;
}
