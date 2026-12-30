import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { profilesApi } from "@/shared/api/profiles";
import { routesApi } from "@/shared/api/routes";
import type { Draft, ProfileRow, Route } from "@/shared/api/types";
import { useConfirm } from "@/shared/ui/confirm-dialog";
import { useToast } from "@/shared/ui/toaster";
import { useErrorToast } from "@/shared/ui/use-error-toast";
import { folderKey } from "./folders/list";
import { draftNames } from "./names";
import { useChangeExit } from "./route/use-change-exit";
import { isActive, type ProfileMap } from "./store";
import { useBulk } from "./use-bulk";

export interface ProfileActions {
  start: (ids: string[]) => Promise<void>;
  stop: (ids: string[]) => Promise<void>;
  /** Starts the stopped ones when any is stopped, otherwise stops them all (Space). */
  toggle: (ids: string[]) => Promise<void>;
  remove: (ids: string[]) => Promise<void>;
  move: (ids: string[], folder: string | null) => Promise<void>;
  assignRoute: (ids: string[], route: Route) => Promise<void>;
  /** Another address for running profiles that go through Tor. */
  changeExit: (ids: string[]) => Promise<boolean>;
  copy: (row: ProfileRow) => Promise<void>;
  /** The names of the profiles made. */
  create: (draft: Draft) => Promise<string[]>;
}

function pick(byId: ProfileMap, ids: string[], test: (row: ProfileRow) => boolean): string[] {
  return ids.filter((id) => {
    const row = byId.get(id);
    return row !== undefined && test(row);
  });
}

const startable = (row: ProfileRow) => !isActive(row.status) && !row.transferred;
const stoppable = (row: ProfileRow) => row.status === "running" || row.status === "starting";

/** Puts profiles in a folder, or in none; those that are there already stay out of it. */
function useMove(byId: ProfileMap): ProfileActions["move"] {
  const { tp } = useI18n();
  const toast = useToast();
  const bulk = useBulk();
  return React.useCallback(
    async (ids, folder) => {
      const away = ids.filter((id) => folderKey(byId.get(id)?.folder ?? "") !== folderKey(folder ?? ""));
      const done = await bulk("move", away, (list, force, operation) => profilesApi.move(list, folder, force, operation), "force_required");
      if (done.length > 0) toast(folder ? tp("move.done", done.length, { folder }) : tp("move.done_root", done.length));
    },
    [bulk, byId, toast, tp],
  );
}

/** The profile actions of the page, each with its confirmations and messages. */
export function useProfileActions(byId: ProfileMap): ProfileActions {
  const { t, tp } = useI18n();
  const toast = useToast();
  const fail = useErrorToast();
  const confirm = useConfirm();
  const bulk = useBulk();
  const move = useMove(byId);
  const changeExit = useChangeExit();

  return React.useMemo<ProfileActions>(() => {
    const start = async (ids: string[]) => {
      await bulk("start", pick(byId, ids, startable), profilesApi.start, "validation_failed");
    };
    const stop = async (ids: string[]) => {
      await bulk("stop", pick(byId, ids, stoppable), profilesApi.stop, "force_required");
    };
    const remove = async (ids: string[]) => {
      if (ids.length === 0) return;
      const single = ids.length === 1 ? byId.get(ids[0]) : undefined;
      const text = single ? t("delete.text_single", { name: single.name }) : tp("delete.text", ids.length);
      if (!(await confirm({ title: t("delete.title"), text, confirm: t("delete.submit"), danger: true }))) return;
      const done = await bulk("remove", ids, profilesApi.remove, "force_required");
      if (done.length > 0) toast(tp("delete.done", done.length));
    };
    const assignRoute = async (ids: string[], route: Route) => {
      await bulk("assign", ids, (list, force, operation) => routesApi.assign(list, route, force, operation), "force_required");
    };
    const copy = async (row: ProfileRow) => {
      const names = [...byId.values()].map((each) => each.name);
      const [name] = draftNames(t("clone.name", { name: row.name }), 1, names);
      try {
        await profilesApi.clone(row.id, name);
        toast(t("clone.done"));
      } catch (thrown) {
        fail(thrown);
      }
    };
    const create = async (draft: Draft) => {
      const call = (names: string[], _override: boolean, operation?: string) => profilesApi.create({ ...draft, names }, operation);
      const done = await bulk("create", draft.names, call, "force_required");
      if (done.length > 0) toast(tp("create.done", done.length));
      return done.map((outcome) => outcome.id);
    };
    const toggle = async (ids: string[]) => {
      const stopped = pick(byId, ids, startable);
      await (stopped.length > 0 ? start(stopped) : stop(ids));
    };
    return { start, stop, toggle, remove, move, assignRoute, changeExit, copy, create };
  }, [bulk, byId, changeExit, confirm, fail, move, t, toast, tp]);
}
