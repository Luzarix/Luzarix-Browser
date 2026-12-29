import * as React from "react";
import { subscribe } from "@/shared/api/events";
import { operationsApi } from "@/shared/api/operations";

export type OperationKind = "create" | "start" | "stop" | "remove" | "move" | "assign" | "change_exit" | "extension";

/** A bulk action the window shows while it runs. */
export interface Operation {
  id: string;
  kind: OperationKind;
  total: number;
  done: number;
  failed: number;
  finished: boolean;
  cancelling: boolean;
}

interface Operations {
  list: Operation[];
  /** Registers an action of `total` items; its id goes with the call. */
  begin: (kind: OperationKind, total: number) => string;
  /** The call returned: the action is over whatever events came. */
  end: (id: string) => void;
  cancel: (id: string) => void;
}

/** Bulk actions of at least this many profiles show their progress. */
export const TRACK_FROM = 10;
/** A finished action stays on the screen this long. */
const LINGER_MS = 1600;

const OperationsContext = React.createContext<Operations | null>(null);

function useOperationList(): Operations {
  const [list, setList] = React.useState<Operation[]>([]);
  const next = React.useRef(1);
  const update = React.useCallback((id: string, change: Partial<Operation>) => {
    setList((current) => current.map((operation) => (operation.id === id ? { ...operation, ...change } : operation)));
  }, []);
  const end = React.useCallback(
    (id: string) => {
      update(id, { finished: true });
      window.setTimeout(() => setList((current) => current.filter((operation) => operation.id !== id)), LINGER_MS);
    },
    [update],
  );
  React.useEffect(
    () =>
      subscribe(() =>
        operationsApi.progress(({ operation, done, failed }) => update(operation, { done, failed })),
      ),
    [update],
  );
  return React.useMemo<Operations>(
    () => ({
      list,
      begin: (kind, total) => {
        const id = `${kind}-${Date.now()}-${next.current++}`;
        setList((current) => [...current, { id, kind, total, done: 0, failed: 0, finished: false, cancelling: false }]);
        return id;
      },
      end,
      cancel: (id) => {
        update(id, { cancelling: true });
        void operationsApi.cancel(id);
      },
    }),
    [end, list, update],
  );
}

/** The bulk actions under way, for the progress strip and for whoever starts one. */
export function OperationsProvider({ children }: { children: React.ReactNode }) {
  const operations = useOperationList();
  return <OperationsContext.Provider value={operations}>{children}</OperationsContext.Provider>;
}

export function useOperations(): Operations {
  const operations = React.useContext(OperationsContext);
  if (!operations) throw new Error("useOperations outside OperationsProvider");
  return operations;
}
