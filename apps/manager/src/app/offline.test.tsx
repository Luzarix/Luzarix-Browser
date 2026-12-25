import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { Toolbar as ProxyToolbar } from "@/features/proxies/toolbar";
import { NO_PROXY_FILTER } from "@/features/proxies/filter";
import { I18nProvider } from "@/i18n/i18n";
import { NO_FILTER } from "@/features/profiles/filters";
import { FoldersPanel } from "@/features/profiles/folders-panel";
import { Toolbar } from "@/features/profiles/toolbar";

const nothing = () => undefined;
const draw = (element: React.ReactNode) => renderToStaticMarkup(<I18nProvider>{element}</I18nProvider>);
const disabled = (html: string) => (html.match(/<button[^>]* disabled=""/g) ?? []).length;

const profiles = (read: boolean, offline: boolean, total: number) =>
  draw(
    <Toolbar view="table" onView={nothing} filter={NO_FILTER} onFilter={nothing} shown={total} total={total} read={read} offline={offline}
      searchRef={{ current: null }} onCreate={nothing} onImport={nothing} />,
  );

const proxies = (read: boolean, offline: boolean) => {
  const state = { proxies: [], loading: false, read, error: null, checking: null, reload: async () => undefined, check: async () => [], cancelCheck: nothing };
  return draw(<ProxyToolbar state={state} filter={NO_PROXY_FILTER} onFilter={nothing} shown={[]} offline={offline} service="auto" onService={nothing} onAdd={nothing} />);
};

describe("pages without the service", () => {
  it("names no count before a list was read, as if the profiles were gone", () => {
    expect(profiles(false, true, 0)).not.toContain("0 profiles");
    expect(proxies(false, true)).not.toContain("0 proxies");
    expect(draw(<FoldersPanel rows={[]} read={false} folder={{ kind: "all" }} onFolder={nothing} />)).not.toContain(">0<");
  });

  it("keeps the counts of a list read before the connection broke", () => {
    expect(profiles(true, true, 40)).toContain("40 profiles");
    expect(proxies(true, true)).toContain("0 proxies");
    expect(draw(<FoldersPanel rows={[]} read folder={{ kind: "all" }} onFolder={nothing} />)).toContain(">0<");
  });

  it("offers nothing that needs the service while it is away", () => {
    expect(disabled(profiles(true, true, 40))).toBe(2);
    expect(disabled(profiles(true, false, 40))).toBe(0);
    expect(proxies(true, true)).toMatch(/data-testid="proxies-add"[^>]* disabled=""|disabled=""[^>]* data-testid="proxies-add"/);
    expect(proxies(true, false)).not.toMatch(/data-testid="proxies-add"[^>]* disabled=""|disabled=""[^>]* data-testid="proxies-add"/);
  });
});
