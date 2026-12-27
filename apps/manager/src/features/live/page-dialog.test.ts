import { describe, expect, it } from "vitest";
import { asker } from "./page-dialog";

describe("asker", () => {
  it("names who asks when the message does not", () => {
    expect(asker({ origin: "https://shop.example", message: "wants to: Show notifications" })).toBe("https://shop.example");
    expect(asker({ message: "Saved." })).toBeUndefined();
  });

  it("does not name a site twice", () => {
    expect(asker({ origin: "http://shop.example", message: "The connection to shop.example is not secure" })).toBeUndefined();
    expect(asker({ origin: "https://shop.example", message: "https://shop.example\nThe site asks for a name." })).toBeUndefined();
  });
});
