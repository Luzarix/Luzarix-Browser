/** Rest between two loads, so that a list that changes a thousand times is read and drawn a few times a second. */
const PAUSE_MS = 300;

/**
 * `load` for events that may come in hundreds: the first call loads at once, and all calls made until `PAUSE_MS` after
 * its end become one more load. `load` reports its own failures; one that throws does not stop the next.
 */
export function coalesced(load: () => Promise<void>): () => void {
  let running = false;
  let again = false;
  const run = async () => {
    running = true;
    do {
      again = false;
      await load().catch(() => undefined);
      await new Promise((resolve) => setTimeout(resolve, PAUSE_MS));
    } while (again);
    running = false;
  };
  return () => {
    if (running) again = true;
    else void run();
  };
}
