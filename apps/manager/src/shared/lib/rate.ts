/** How fast bytes arrive, over the last seconds. Pure functions. */

export interface Sample {
  /** Milliseconds. */
  at: number;
  bytes: number;
}

const WINDOW_MS = 6000;
/** A speed told from less would jump. */
const LEAST_MS = 1000;

/** The samples with the next one; they begin anew when the bytes do. */
export function sampled(samples: Sample[], next: Sample): Sample[] {
  const last = samples.at(-1);
  if (last && next.bytes < last.bytes) return [next];
  return [...samples.filter((sample) => next.at - sample.at <= WINDOW_MS), next];
}

/** Bytes a second; null while it cannot be told. */
export function speedOf(samples: Sample[]): number | null {
  const [first, last] = [samples[0], samples.at(-1)];
  if (!first || !last || last.at - first.at < LEAST_MS || last.bytes <= first.bytes) return null;
  return ((last.bytes - first.bytes) / (last.at - first.at)) * 1000;
}
