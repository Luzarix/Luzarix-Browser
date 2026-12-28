import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { foldersApi } from "@/shared/api/folders";
import { asCommandError } from "@/shared/api/invoke";
import type { ProfileColor } from "@/shared/api/types";
import { useConfirm } from "@/shared/ui/confirm-dialog";
import { useToast } from "@/shared/ui/toaster";
import { useErrorToast } from "@/shared/ui/use-error-toast";
import type { Folder } from "./list";

/** What can be done with folders; each resolves to whether it was. */
export interface FolderActions {
  create: (name: string, color?: ProfileColor) => Promise<boolean>;
  rename: (folder: string, name: string) => Promise<boolean>;
  setColor: (folder: string, color?: ProfileColor) => Promise<boolean>;
  remove: (folder: Folder) => Promise<boolean>;
}

/** Runs a change of a folder; when profiles in it belong to another program, asks and repeats it for them too. */
function useChange(reload: () => Promise<void>) {
  const { t } = useI18n();
  const confirm = useConfirm();
  const fail = useErrorToast();
  return React.useCallback(
    async (change: (force: boolean) => Promise<unknown>): Promise<boolean> => {
      try {
        await change(false).catch(async (thrown) => {
          const { kind, detail } = asCommandError(thrown);
          if (kind !== "force_required") throw thrown;
          const sure = await confirm({ title: t("force.title"), text: t("folders.force", { owner: detail ?? "?" }), confirm: t("force.submit") });
          return sure ? change(true) : Promise.reject(null);
        });
      } catch (thrown) {
        if (thrown !== null) fail(thrown);
        return false;
      }
      await reload();
      return true;
    },
    [confirm, fail, reload, t],
  );
}

/** The changes of folders, with their questions and messages. */
export function useFolderActions(reload: () => Promise<void>): FolderActions {
  const { t, tp } = useI18n();
  const toast = useToast();
  const confirm = useConfirm();
  const change = useChange(reload);
  return React.useMemo<FolderActions>(
    () => ({
      create: (name, color) => change(() => foldersApi.create(name, color)),
      rename: (folder, name) => change((force) => foldersApi.rename(folder, name, force)),
      setColor: (folder, color) => change(() => foldersApi.setColor(folder, color)),
      remove: async ({ name, count }) => {
        const question = { title: t("folders.delete_title", { name }), text: tp("folders.delete_text", count), confirm: t("folders.delete"), danger: true };
        if (count > 0 && !(await confirm(question))) return false;
        const done = await change((force) => foldersApi.remove(name, force));
        if (done) toast(t("folders.deleted", { name }));
        return done;
      },
    }),
    [change, confirm, t, toast, tp],
  );
}
