import * as React from "react";
import { serviceEvents, subscribe } from "@/shared/api/events";
import { percentOf } from "./transfer";

/** How far the service is with a transfer file whose path ends with `file`, in per cent; null before it says so or while nothing runs (`file` null). */
export function useProgress(method: "profile.export_progress" | "profile.import_progress", file: string | null): number | null {
  const [percent, setPercent] = React.useState<number | null>(null);
  React.useEffect(() => {
    if (!file) return;
    const stop = subscribe(() =>
      serviceEvents.batch((notices) => {
        const told = percentOf(notices, method, file);
        if (told !== null) setPercent(told);
      }),
    );
    return () => {
      stop();
      setPercent(null);
    };
  }, [method, file]);
  return file ? percent : null;
}
