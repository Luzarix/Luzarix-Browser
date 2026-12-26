import { describe, expect, it } from "vitest";
import { namedCountries, routeWarnings } from "./route-notice";

describe("notices about a route", () => {
  const warning = (message_key: string, args?: Record<string, string>) => ({ method: "profile.warning", params: { id: "p1", source: "network", message_key, args } });

  it("takes the warnings about the route and leaves the others", () => {
    const moved = warning("network.exit_moved", { from: "DE", to: "FR" });
    expect(routeWarnings([moved, warning("engine.other"), { method: "profile.state", params: { id: "p1" } }])).toEqual([
      { id: "p1", key: "network.exit_moved", args: { from: "DE", to: "FR" } },
    ]);
    expect(routeWarnings([warning("network.geo_unresolved")])[0].args).toEqual({});
    expect(routeWarnings([warning("network.no_exit", { reason: "none of 4 services answered" })])).toHaveLength(1);
    expect(routeWarnings([warning("network.exit_system", { exit: "Linux / Android", profile: "Windows" })])).toHaveLength(1);
  });

  it("names countries in the language of the window", () => {
    expect(namedCountries({ from: "DE", to: "FR" }, "ru")).toEqual({ from: "Германия", to: "Франция" });
    expect(namedCountries({ reason: "none of 4 services answered" }, "en")).toEqual({ reason: "none of 4 services answered" });
  });
});
