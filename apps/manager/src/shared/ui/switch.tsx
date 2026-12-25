import { Switch as Primitive } from "radix-ui";
import { cn } from "@/shared/lib/cn";

/** An on / off switch; on, it glows in the brand's blue. */
export function Switch({ className, ...props }: Primitive.SwitchProps) {
  return (
    <Primitive.Root
      className={cn(
        "relative inline-flex h-[22px] w-10 shrink-0 cursor-pointer items-center rounded-full border border-white/15 bg-white/[0.1] transition-[background-color,border-color] duration-100",
        "focus-visible:shadow-glow focus-visible:outline-none data-[state=checked]:border-brand-400 data-[state=checked]:bg-brand-500 data-[state=checked]:shadow-[0_0_14px_-4px_rgba(91,140,255,.9)]",
        "disabled:cursor-default disabled:opacity-45",
        className,
      )}
      {...props}
    >
      <Primitive.Thumb className="block size-4 translate-x-0.5 rounded-full bg-white shadow-[0_1px_3px_rgba(0,0,0,.4)] transition-transform duration-100 ease-lx data-[state=checked]:translate-x-[18px]" />
    </Primitive.Root>
  );
}
