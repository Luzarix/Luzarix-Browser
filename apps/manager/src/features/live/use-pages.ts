import * as React from "react";
import { subscribe } from "@/shared/api/events";
import { liveApi, type Page } from "@/shared/api/live";

/** One call at a time; asked again meanwhile, it runs once more after that. */
export function oneAtATime(work: () => Promise<void>): () => void {
  let running = false;
  let again = false;
  const run = async () => {
    if (running) {
      again = true;
      return;
    }
    running = true;
    do {
      again = false;
      await work();
    } while (again);
    running = false;
  };
  return () => void run();
}

/** The tabs of a running profile, kept up to date. */
export function usePages(id: string): Page[] {
  const [pages, setPages] = React.useState<Page[]>([]);
  React.useEffect(() => {
    let live = true;
    const load = oneAtATime(() =>
      liveApi.pages(id).then(
        (list) => {
          if (live) setPages(list);
        },
        // The profile may be stopping; the next change asks again.
        () => undefined,
      ),
    );
    const stop = subscribe(() => liveApi.pagesChanged(load));
    load();
    return () => {
      live = false;
      stop();
    };
  }, [id]);
  return pages;
}
