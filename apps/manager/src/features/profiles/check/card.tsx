/** The cards of the Check screen. */

export const CARD = "flex flex-col gap-2.5 rounded-[14px] border border-white/[0.07] bg-surface-2/50 p-4";

export function Heading({ children }: { children: React.ReactNode }) {
  return <h4 className="text-[11px] font-semibold tracking-[0.08em] text-text-3 uppercase">{children}</h4>;
}
