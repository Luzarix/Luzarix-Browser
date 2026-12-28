import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { asCommandError } from "@/shared/api/invoke";
import { errorDetail, errorText } from "@/shared/lib/error-text";
import { useToast } from "./toaster";

/** Tells of anything a command threw: the text of the window, and what the service said about it. */
export function useErrorToast(): (thrown: unknown) => void {
  const { t } = useI18n();
  const toast = useToast();
  return React.useCallback(
    (thrown) => {
      const error = asCommandError(thrown);
      toast(errorText(t, error), "error", errorDetail(t, error));
    },
    [t, toast],
  );
}
