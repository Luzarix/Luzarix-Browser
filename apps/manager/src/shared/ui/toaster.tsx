import * as React from "react";
import { Check, CircleAlert } from "lucide-react";
import { IconPlate } from "./icon-plate";

type Tone = "info" | "error";

interface Toast {
  id: number;
  tone: Tone;
  message: string;
}

const ToastContext = React.createContext<(message: string, tone?: Tone) => void>(() => {});

/** Short messages at the foot of the window, beside the sidebar: the buttons of dialogs and the bar of selected profiles
 * are on the other side. They leave by themselves. */
export function Toaster({ children }: { children: React.ReactNode }) {
  const [toasts, setToasts] = React.useState<Toast[]>([]);
  const next = React.useRef(1);
  const show = React.useCallback((message: string, tone: Tone = "info") => {
    const id = next.current++;
    setToasts((list) => [...list.slice(-3), { id, tone, message }]);
    window.setTimeout(() => setToasts((list) => list.filter((toast) => toast.id !== id)), tone === "error" ? 7000 : 3500);
  }, []);
  return (
    <ToastContext.Provider value={show}>
      {children}
      <div role="status" data-testid="messages" className="pointer-events-none fixed bottom-6 left-[110px] z-[60] flex max-w-[min(380px,60vw)] flex-col items-start gap-2">
        {toasts.map((toast) => (
          <ToastCard key={toast.id} toast={toast} />
        ))}
      </div>
    </ToastContext.Provider>
  );
}

/** A message lit from above in the colour of what it says. */
function ToastCard({ toast }: { toast: Toast }) {
  const failed = toast.tone === "error";
  return (
    <div data-tone={toast.tone} data-hue={failed ? "danger" : "success"} className="lx-lit pointer-events-auto flex animate-rise items-center gap-3 rounded-[16px] p-3 pr-4 text-[13px] shadow-e4">
      <IconPlate>{failed ? <CircleAlert /> : <Check />}</IconPlate>
      <span className="min-w-0 break-words whitespace-pre-line">{toast.message}</span>
    </div>
  );
}

export function useToast() {
  return React.useContext(ToastContext);
}
