import { cn } from "@/shared/lib/cn";

const TINTS = {
  blue: "rgba(91,140,255,.38)",
  sky: "rgba(91,140,255,.30)",
  violet: "rgba(123,92,255,.32)",
  cyan: "rgba(53,208,230,.20)",
} as const;

/**
 * A round flare of the brand's light behind content (the nebula of the site): it lifts dark areas and
 * breathes slowly. Place it in a `relative` parent; it never takes the pointer.
 */
export function Glow({ tint = "blue", className, still }: { tint?: keyof typeof TINTS; className?: string; still?: boolean }) {
  return (
    <span
      aria-hidden
      // closest-side: the light fades out inside the box, so no edge of it ever shows.
      style={{ background: `radial-gradient(closest-side, ${TINTS[tint]}, transparent)` }}
      className={cn("pointer-events-none absolute rounded-full blur-2xl", !still && "animate-glow-breathe", className)}
    />
  );
}
