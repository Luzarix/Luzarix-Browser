import { describe, expect, it } from "vitest";
import { errorText } from "@/shared/lib/error-text";
import { translate } from "@/i18n/catalog";
import { extensionPaths, fileName } from "./sources";
import { changesExtensions } from "./use-changes";

describe("dropped extensions", () => {
  it("are folders and packages, not the files of other screens", () => {
    const paths = ["C:\\Extensions\\notes", "C:\\notes.CRX", "C:\\notes.zip", "C:\\shop.lbprofile", "C:\\cookies.txt"];
    expect(extensionPaths(paths)).toEqual(paths.slice(0, 3));
  });

  it("are named by the last part of their path", () => {
    expect(fileName("C:\\Extensions\\notes\\")).toBe("notes");
    expect(fileName("/home/user/notes.zip")).toBe("notes.zip");
  });
});

describe("changes of extensions", () => {
  it("are those of the profile, and its starts and stops", () => {
    const changed = (method: string, params: Record<string, unknown>) => changesExtensions([{ method, params }], "a");
    expect(changed("extensions.changed", { profile: "a", enabled: [] })).toBe(true);
    expect(changed("extensions.changed", { profile: "b", enabled: [] })).toBe(false);
    expect(changed("profile.state", { id: "a", status: "running" })).toBe(true);
    expect(changed("profile.state", { id: "a", status: "starting" })).toBe(false);
    expect(changed("proxy.health", {})).toBe(false);
  });
});

describe("error texts", () => {
  const t = (key: string) => translate("en", key);

  it("name the cause when it has a text, else the kind, else what the service said", () => {
    const error = (kind: string, detail?: string) => errorText(t, { kind, message: "said", detail });
    expect(error("invalid_params", "extension_signature")).toBe(translate("en", "errors.extension_signature"));
    expect(error("invalid_params", "some-owner/1.0")).toBe(translate("en", "errors.invalid_params"));
    expect(error("unknown_kind")).toBe("said");
  });
});
