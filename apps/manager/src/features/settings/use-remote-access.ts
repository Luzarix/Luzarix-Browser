import * as React from "react";
import { asCommandError } from "@/shared/api/invoke";
import { remoteAccessApi } from "@/shared/api/settings";
import type { CommandError, RemoteAccessStatus } from "@/shared/api/types";

export interface RemoteAccessState {
  status: RemoteAccessStatus | null;
  error: CommandError | null;
  /** Puts the token on the clipboard; it is never shown nor kept in the window. */
  copyToken: () => Promise<boolean>;
  /** Makes another token; whoever used the old one is disconnected. */
  replaceToken: () => Promise<boolean>;
}

/** How long a status is shown before it is read again. */
const REFRESH_MS = 5000;

/** The network listener of the service as it is now, read again at every `round` and now and then. */
export function useRemoteAccess(round: number): RemoteAccessState {
  const [status, setStatus] = React.useState<RemoteAccessStatus | null>(null);
  const [error, setError] = React.useState<CommandError | null>(null);
  React.useEffect(() => {
    let live = true;
    const read = () => {
      remoteAccessApi.status().then((now) => live && setStatus(now), () => undefined);
    };
    read();
    const timer = setInterval(read, REFRESH_MS);
    return () => {
      live = false;
      clearInterval(timer);
    };
  }, [round]);
  const run = async (action: () => Promise<unknown>) => {
    try {
      await action();
      setError(null);
      return true;
    } catch (thrown) {
      setError(asCommandError(thrown));
      return false;
    }
  };
  return {
    status,
    error,
    copyToken: () => run(async () => navigator.clipboard.writeText((await remoteAccessApi.token()).token)),
    replaceToken: () => run(() => remoteAccessApi.replaceToken()),
  };
}
