import { describe, expect, it } from "vitest";
import { translate } from "@/i18n/catalog";
import { errorDetail, errorReport, errorText } from "./error-text";

const t = (key: string) => translate("en", key);

describe("an error", () => {
  it("is shown in the words of the window and copied with those of the service", () => {
    const error = { kind: "engine_unavailable", message: "cannot reach the channel: 404" };
    expect(errorText(t, error)).toBe(translate("en", "errors.engine_unavailable"));
    expect(errorDetail(t, error)).toBe("cannot reach the channel: 404 (engine_unavailable)");
    expect(errorReport(t, error)).toBe(`${errorText(t, error)}\n${errorDetail(t, error)}`);
  });

  it("without words of the window does not repeat itself", () => {
    const error = { kind: "something_else", message: "the disk is full", detail: "disk_full" };
    expect(errorText(t, error)).toBe("the disk is full");
    expect(errorDetail(t, error)).toBe("something_else, disk_full");
  });
});
