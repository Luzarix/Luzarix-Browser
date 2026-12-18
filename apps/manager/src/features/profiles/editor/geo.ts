/** The geolocation field: `auto`, `block`, or coordinates fixed by hand (`lbp/1` `locale.geolocation`). */

export interface Coordinates {
  latitude: number;
  longitude: number;
  accuracy_m: number;
}

/** Accuracy when the text gives none, in metres. */
const ACCURACY = 50;

export function isCoordinates(value: unknown): value is Coordinates {
  return typeof value === "object" && value !== null && "latitude" in value && "longitude" in value;
}

export function coordinatesText(value: Coordinates): string {
  return `${value.latitude}, ${value.longitude}, ${value.accuracy_m}`;
}

/** `latitude, longitude[, accuracy m]` within the limits of `lbp/1`; undefined when the text is not that. */
export function coordinatesOf(text: string): Coordinates | undefined {
  const parts = text.split(/[\s,;]+/).filter(Boolean).map(Number);
  if (parts.length < 2 || parts.length > 3 || parts.some((part) => !Number.isFinite(part))) return undefined;
  const [latitude, longitude, accuracy = ACCURACY] = parts;
  const inside = Math.abs(latitude) <= 90 && Math.abs(longitude) <= 180 && accuracy >= 1 && accuracy <= 100000;
  return inside ? { latitude, longitude, accuracy_m: accuracy } : undefined;
}

/** Where fixed coordinates start: the position the profile resolved last (its exit's city), else 0, 0. */
export function startingPoint(resolved: unknown): Coordinates {
  return isCoordinates(resolved) ? resolved : { latitude: 0, longitude: 0, accuracy_m: ACCURACY };
}
