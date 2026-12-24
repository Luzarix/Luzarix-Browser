import { Tabs as Primitive } from "radix-ui";
import { cn } from "@/shared/lib/cn";

/** Tabs of an editor: a row of labels over panels (`TabPanel`). */
export function Tabs({ className, ...props }: Primitive.TabsProps) {
  return <Primitive.Root className={cn("flex min-h-0 flex-col", className)} {...props} />;
}

export function TabList({ tabs, className }: { tabs: { value: string; label: string }[]; className?: string }) {
  return (
    <Primitive.List className={cn("flex shrink-0 gap-1 border-b border-white/[0.1]", className)}>
      {tabs.map((tab) => (
        <Primitive.Trigger
          key={tab.value}
          value={tab.value}
          className={cn(
            "relative -mb-px h-9 cursor-pointer rounded-[8px] px-3 text-[13px] font-medium text-text-2 transition-[color,box-shadow] duration-200 hover:bg-white/[0.07] hover:text-foreground focus-visible:shadow-glow focus-visible:outline-none",
            "data-[state=active]:text-foreground data-[state=active]:after:absolute data-[state=active]:after:inset-x-2 data-[state=active]:after:bottom-0",
            "data-[state=active]:after:h-0.5 data-[state=active]:after:rounded-full data-[state=active]:after:bg-brand-400",
            "data-[state=active]:after:shadow-[0_0_10px_rgba(91,140,255,.9)]",
          )}
        >
          {tab.label}
        </Primitive.Trigger>
      ))}
    </Primitive.List>
  );
}

export function TabPanel({ className, ...props }: Primitive.TabsContentProps) {
  return <Primitive.Content className={cn("min-h-0 flex-1 overflow-y-auto pt-4 focus:outline-none", className)} {...props} />;
}
