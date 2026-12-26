import * as React from "react";
import { CircleHelp, TriangleAlert } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { Button } from "./button";
import { Dialog } from "./dialog";

export interface ConfirmOptions {
  title: string;
  text: string;
  confirm: string;
  danger?: boolean;
}

type Ask = (options: ConfirmOptions) => Promise<boolean>;

const ConfirmContext = React.createContext<Ask>(() => Promise.resolve(false));

interface Pending extends ConfirmOptions {
  resolve: (answer: boolean) => void;
}

/** One confirmation at a time, asked from anywhere with `useConfirm()`. */
export function ConfirmProvider({ children }: { children: React.ReactNode }) {
  const { t } = useI18n();
  const [pending, setPending] = React.useState<Pending | null>(null);
  const ask = React.useCallback<Ask>((options) => new Promise((resolve) => setPending({ ...options, resolve })), []);
  const answer = (value: boolean) => {
    pending?.resolve(value);
    setPending(null);
  };
  return (
    <ConfirmContext.Provider value={ask}>
      {children}
      <Dialog
        open={pending !== null}
        onOpenChange={(open) => !open && answer(false)}
        title={pending?.title ?? ""}
        icon={pending?.danger ? TriangleAlert : CircleHelp}
        hue={pending?.danger ? "danger" : "brand"}
        className="w-[min(440px,92vw)]"
        footer={
          <>
            <Button variant="ghost" onClick={() => answer(false)}>
              {t("confirm.cancel")}
            </Button>
            <Button variant={pending?.danger ? "destructive" : "primary"} autoFocus onClick={() => answer(true)}>
              {pending?.confirm}
            </Button>
          </>
        }
      >
        <p className="text-[13px] leading-relaxed text-text-2">{pending?.text}</p>
      </Dialog>
    </ConfirmContext.Provider>
  );
}

export function useConfirm(): Ask {
  return React.useContext(ConfirmContext);
}
