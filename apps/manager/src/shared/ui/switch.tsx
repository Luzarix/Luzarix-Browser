import { Switch as Primitive } from "radix-ui";
import { cn } from "@/shared/lib/cn";

/** An on / off switch; on, it glows in the brand's blue. */
export function Switch({ className, ...props }: Primitive.SwitchProps) {
  return (
    <Primitive.Root
      className={cn(
        "relative inline-flex h-5 w-9 shrink-0 cursor-pointer items-center rounded-full border border-line bg-surface-3 transition-[background,box-shadow] duration-200 ease-lx",
        "focus-visible:shadow-glow focus-visible:outline-none data-[state=checked]:border-brand-400/60 data-[state=checked]:bg-brand-500",
        "data-[state=checked]:shadow-[0_0_14px_-2px_rgba(46,91,240,.8)] disabled:cursor-default disabled:opacity-45",
        className,
      )}
      {...props}
    >
      <Primitive.Thumb className="block size-3.5 translate-x-0.5 rounded-full bg-white shadow transition-transform duration-200 ease-lx data-[state=checked]:translate-x-[18px]" />
    </Primitive.Root>
  );
}
