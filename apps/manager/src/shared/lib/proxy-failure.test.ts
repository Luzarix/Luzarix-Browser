import { expect, test } from "vitest";
import en from "@/i18n/en.json";
import ru from "@/i18n/ru.json";
import type { ProxyFailure } from "@/shared/api/proxy-types";
import { proxyFailure } from "./proxy-failure";

const REASONS: Record<ProxyFailure, true> = { unreachable: true, auth: true, refused: true, protocol: true, resolve: true, no_exit: true };

test.each([en, ru] as Record<string, string>[])("every reason has a text of its own", (texts) => {
  const t = (key: string) => texts[key] ?? key;
  const shown = Object.keys(REASONS).map((reason) => proxyFailure(t, { ok: false, checked_at: "", reason: reason as ProxyFailure }));
  expect(new Set(shown).size).toBe(shown.length);
  expect(shown.filter((text) => text.startsWith("proxies."))).toEqual([]);
  expect(proxyFailure(t, { ok: false, checked_at: "" })).toBe(texts["proxies.failed"]);
});
