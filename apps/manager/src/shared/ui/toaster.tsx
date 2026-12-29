import * as React from "react";
import { Check, CircleAlert, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { lifetime, type Lifetime } from "@/shared/lib/lifetime";
import { CopyButton } from "./copy-button";
import { IconPlate } from "./icon-plate";

type Tone = "info" | "error";

interface Toast {
  id: number;
  tone: Tone;
  message: string;
  /** What the service said about it: for somebody who looks for the cause. */
  detail?: string;
}

type Show = (message: string, tone?: Tone, detail?: string) => void;

const LIFE_MS: Record<Tone, number> = { info: 3500, error: 12_000 };

const ToastContext = React.createContext<Show>(() => {});

/** Short messages at the foot of the window, beside the sidebar: the buttons of dialogs are on the other side, and the bar
 * of selected profiles is under them. They lie above dialogs and below menus and lists: what somebody has just opened is
 * not covered. They leave by themselves, but not while the pointer or the focus is on them. */
export function Toaster({ children }: { children: React.ReactNode }) {
  const [toasts, setToasts] = React.useState<Toast[]>([]);
  const next = React.useRef(1);
  const show = React.useCallback<Show>((message, tone = "info", detail) => {
    const id = next.current++;
    setToasts((list) => [...list.slice(-3), { id, tone, message, detail }]);
  }, []);
  const close = React.useCallback((id: number) => setToasts((list) => list.filter((toast) => toast.id !== id)), []);
  return (
    <ToastContext.Provider value={show}>
      {children}
      <div role="status" data-testid="messages" className="pointer-events-none fixed bottom-6 in-[body:has([data-bar=selection])]:bottom-[84px] left-[110px] z-[60] flex max-w-[min(420px,60vw)] flex-col items-start gap-2">
        {toasts.map((toast) => (
          <ToastCard key={toast.id} toast={toast} onClose={close} />
        ))}
      </div>
    </ToastContext.Provider>
  );
}

/** Whether something happened on a message: the dialog under it stays open. */
export function onMessage(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest("[data-testid=messages]") !== null;
}

/** Runs the message's time, held by the pointer and by the focus. */
function useLife({ id, tone }: Toast, onClose: (id: number) => void) {
  const life = React.useRef<Lifetime | null>(null);
  const [pointer, setPointer] = React.useState(false);
  const [focus, setFocus] = React.useState(false);
  React.useEffect(() => {
    const running = lifetime(LIFE_MS[tone], () => onClose(id));
    life.current = running;
    return running.cancel;
  }, [id, tone, onClose]);
  const held = pointer || focus;
  React.useEffect(() => {
    if (held) life.current?.hold();
    else life.current?.release();
  }, [held]);
  return {
    onPointerEnter: () => setPointer(true),
    onPointerLeave: () => setPointer(false),
    onFocus: () => setFocus(true),
    onBlur: () => setFocus(false),
  };
}

/** A message lit from above in the colour of what it says. Its text can be selected; an error is copied with its detail
 * and closed by its own buttons. */
function ToastCard({ toast, onClose }: { toast: Toast; onClose: (id: number) => void }) {
  const { t } = useI18n();
  const { id, message, detail } = toast;
  const failed = toast.tone === "error";
  const life = useLife(toast, onClose);
  return (
    <div data-tone={toast.tone} data-hue={failed ? "danger" : "success"} {...life}
      className={cn("lx-lit pointer-events-auto flex max-w-full animate-rise items-center gap-3 rounded-[16px] p-3 text-[13px] shadow-e4", failed ? "pr-2.5" : "pr-4")}>
      <IconPlate className={cn(detail && "self-start")}>{failed ? <CircleAlert /> : <Check />}</IconPlate>
      <div className="flex min-w-0 cursor-text flex-col gap-1 break-words whitespace-pre-line select-text">
        <span>{message}</span>
        {detail && <span className="line-clamp-3 text-[12px] leading-snug text-text-2" title={detail}>{detail}</span>}
      </div>
      {failed && (
        <div className="flex shrink-0 self-start">
          <CopyButton text={detail ? `${message}\n${detail}` : message} />
          <button type="button" data-testid="message-close" aria-label={t("window.close")} title={t("window.close")} onClick={() => onClose(id)}
            className="grid size-7 cursor-pointer place-items-center rounded-full text-text-2 outline-none transition-colors duration-100 hover:bg-white/[0.09] hover:text-foreground focus-visible:shadow-glow">
            <X className="size-3.5" />
          </button>
        </div>
      )}
    </div>
  );
}

export function useToast(): Show {
  return React.useContext(ToastContext);
}
