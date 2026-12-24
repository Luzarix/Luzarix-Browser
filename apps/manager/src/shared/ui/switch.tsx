import { Switch as Primitive } from "radix-ui";
import { cn } from "@/shared/lib/cn";

/** An on / off switch; on, it glows in the brand's blue. */
export function Switch({ className, ...props }: Primitive.SwitchProps) {
  return (
    <Primitive.Root
      className={cn(
        "relative inline-flex h-5 w-9 shrink-0 cursor-pointer items-center rounded-full border border-line bg-surface-3 transition-[background] duration-100",
        "focus-visible:shadow-glow focus-visible:outline-none data-[state=checked]:border-brand-400/60 data-[state=checked]:bg-brand-500",
        "disabled:cursor-default disabled:opacity-45",
        className,
      )}
      {...props}
    >
      <Primitive.Thumb className="block size-3.5 translate-x-0.5 rounded-full bg-white shadow transition-transform duration-100 ease-lx data-[state=checked]:translate-x-[18px]" />
    </Primitive.Root>
  );
}
