import * as React from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { subscribe } from "@/shared/api/events";
import { asCommandError } from "@/shared/api/invoke";
import { programApi } from "@/shared/api/program";
import { transferApi, type ImportPreview, type ImportResult, type OnConflict } from "@/shared/api/transfer";
import type { CommandError } from "@/shared/api/types";

export interface ImportState {
  path: string;
  password: string;
  preview: ImportPreview | null;
  onConflict: OnConflict;
  extensions: boolean;
  busy: "opening" | "adding" | null;
  error: CommandError | null;
  set: (patch: Partial<Pick<ImportState, "path" | "password" | "onConflict" | "extensions">>) => void;
  /** Reads the file's preview; nothing is written. */
  open: () => Promise<void>;
  /** Adds the previewed profiles; resolves to the result (null: failed). */
  add: () => Promise<ImportResult | null>;
}

type Fields = Pick<ImportState, "path" | "password" | "preview" | "onConflict" | "extensions" | "busy" | "error">;

const EMPTY: Fields = { path: "", password: "", preview: null, onConflict: "update", extensions: false, busy: null, error: null };

/** The Import dialog of a `.lbprofile` file at `initialPath` (null: closed). */
export function useImport(initialPath: string | null): ImportState {
  const [fields, setFields] = React.useState<Fields>(EMPTY);
  const [shownFor, setShownFor] = React.useState<string | null>(null);
  if (initialPath !== shownFor) {
    setShownFor(initialPath);
    setFields({ ...EMPTY, path: initialPath ?? "" });
  }
  const update = (patch: Partial<Fields>) => setFields((current) => ({ ...current, ...patch }));
  const open = async () => {
    update({ busy: "opening", error: null, preview: null });
    try {
      update({ preview: await transferApi.preview(fields.path.trim(), fields.password) });
    } catch (thrown) {
      update({ error: asCommandError(thrown) });
    } finally {
      update({ busy: null });
    }
  };
  const add = async () => {
    update({ busy: "adding", error: null });
    try {
      return await transferApi.import(fields.path.trim(), fields.password, fields.onConflict, fields.extensions);
    } catch (thrown) {
      update({ error: asCommandError(thrown) });
      return null;
    } finally {
      update({ busy: null });
    }
  };
  return { ...fields, set: (patch) => update({ ...patch, ...("path" in patch || "password" in patch ? { preview: null } : {}) }), open, add };
}

/** Calls `onFile` with the path of a `.lbprofile` file the system opened with the manager, before or while it runs. */
export function useOpenedTransferFile(onFile: (path: string) => void) {
  const latest = React.useRef(onFile);
  React.useEffect(() => {
    latest.current = onFile;
  });
  React.useEffect(() => {
    const take = () => {
      programApi.openedFiles().then((files) => {
        const newest = files.at(-1);
        if (newest) latest.current(newest);
      }, () => undefined);
    };
    take();
    return subscribe(() => programApi.onFilesOpened(take));
  }, []);
}

/** Calls `onFile` with the path of a `.lbprofile` file dropped onto the window. */
export function useDroppedTransferFile(onFile: (path: string) => void) {
  const latest = React.useRef(onFile);
  React.useEffect(() => {
    latest.current = onFile;
  });
  React.useEffect(() => {
    let unlisten: (() => void) | null = null;
    let live = true;
    getCurrentWebview()
      .onDragDropEvent((event) => {
        const file = event.payload.type === "drop" ? event.payload.paths.find((path) => path.toLowerCase().endsWith(".lbprofile")) : undefined;
        if (file) latest.current(file);
      })
      .then((stop) => {
        if (live) unlisten = stop;
        else stop();
      }, () => undefined);
    return () => {
      live = false;
      unlisten?.();
    };
  }, []);
}
