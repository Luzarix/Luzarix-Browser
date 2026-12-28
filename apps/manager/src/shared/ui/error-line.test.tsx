import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { I18nProvider } from "@/i18n/i18n";
import { ErrorLine } from "./error-line";
import { FailedState } from "./failed-state";

const ERROR = { kind: "engine_unavailable", message: "cannot reach the channel: 404" };
const draw = (element: React.ReactNode) => renderToStaticMarkup(<I18nProvider>{element}</I18nProvider>);

describe("a text of an error", () => {
  it("can be selected and copied where it happened", () => {
    const html = draw(<ErrorLine error={ERROR} lead="It did not work." />);
    expect(html).toContain("select-text");
    expect(html).toContain('data-testid="copy"');
    expect(html).toContain(">It did not work. ");
  });

  it("can be copied from a screen that could not be read", () => {
    const html = draw(<FailedState error={ERROR} onRetry={() => undefined} />);
    expect(html).toContain('data-testid="copy"');
    expect(html).toContain("cannot reach the channel: 404 (engine_unavailable)");
  });
});
