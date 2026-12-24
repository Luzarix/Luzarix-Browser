import { describe, expect, it } from "vitest";
import { addressOf, fitted, pictureName, shownAddress } from "./address";

describe("the address box", () => {
  it("opens addresses and searches for words", () => {
    expect(addressOf(" example.com ")).toBe("https://example.com");
    expect(addressOf("http://a.example/x")).toBe("http://a.example/x");
    expect(addressOf("shop.example:8080/cart")).toBe("https://shop.example:8080/cart");
    expect(addressOf("how to bake")).toBe("https://www.google.com/search?q=how%20to%20bake");
  });

  it("shows a page's address, and nothing for a blank page", () => {
    expect(shownAddress("https://example.com/a")).toBe("https://example.com/a");
    expect(shownAddress("about:blank")).toBe("");
    expect(shownAddress("chrome://newtab/")).toBe("");
  });
});

describe("the page's place", () => {
  it("keeps the frame's proportions, centred", () => {
    expect(fitted({ x: 0, y: 48, width: 1000, height: 800 }, [1920, 1080])).toEqual({ x: 0, y: 167, width: 1000, height: 562 });
    expect(fitted({ x: 0, y: 0, width: 10, height: 10 }, [0, 0])).toEqual({ x: 0, y: 0, width: 10, height: 10 });
  });
});

describe("a picture of the page", () => {
  it("is named after the site and the moment", () => {
    const at = new Date(2026, 11, 3, 4, 5, 9);
    expect(pictureName("https://shop.example:8080/cart?x=1", at)).toBe("shop.example 2026-12-03 04-05-09.png");
    expect(pictureName("about:blank", at)).toBe("page 2026-12-03 04-05-09.png");
  });
});
