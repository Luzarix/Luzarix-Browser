import * as React from "react";
import { CircleAlert, CircleCheck } from "lucide-react";
import { cn } from "@/shared/lib/cn";

type Tone = "info" | "error";

interface Toast {
  id: number;
  tone: Tone;
  message: string;
}

const ToastContext = React.createContext<(message: string, tone?: Tone) => void>(() => {});

/** Short messages in the corner of the window; they leave by themselves. */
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
      <div role="status" data-testid="messages" className="pointer-events-none fixed right-4 bottom-4 z-[60] flex w-[min(380px,90vw)] flex-col gap-2">
        {toasts.map((toast) => (
          <ToastCard key={toast.id} toast={toast} />
        ))}
      </div>
    </ToastContext.Provider>
  );
}

function ToastCard({ toast }: { toast: Toast }) {
  return (
    <div
      data-tone={toast.tone}
      className={cn(
        "lx-surface lx-float pointer-events-auto flex animate-rise items-start gap-2.5 rounded-[12px] px-3.5 py-3 text-[13px]",
        toast.tone === "error" && "border-danger/30",
      )}
    >
      {toast.tone === "error" ? (
        <CircleAlert className="mt-px size-4 shrink-0 text-danger" />
      ) : (
        <CircleCheck className="mt-px size-4 shrink-0 text-success" />
      )}
      <span className="break-words whitespace-pre-line">{toast.message}</span>
    </div>
  );
}

export function useToast() {
  return React.useContext(ToastContext);
}
