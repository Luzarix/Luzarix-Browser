import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { routesApi } from "@/shared/api/routes";
import { useToast } from "@/shared/ui/toaster";
import { useBulk } from "../use-bulk";

/** Gives running profiles that go through Tor another address; whether any got one. */
export function useChangeExit(): (ids: string[]) => Promise<boolean> {
  const { t } = useI18n();
  const toast = useToast();
  const bulk = useBulk();
  return React.useCallback(
    async (ids) => {
      const done = await bulk("change_exit", ids, routesApi.changeExit, "force_required");
      if (done.length > 0) toast(t("tor.changed"));
      return done.length > 0;
    },
    [bulk, t, toast],
  );
}
