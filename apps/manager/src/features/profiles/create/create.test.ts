import { describe, expect, it } from "vitest";
import { countryOptions, gpuName } from "./describe";

describe("describe", () => {
  it("names a graphics card from its set", () => {
    expect(gpuName("nvidia-geforce-gtx-1660-d3d11-win11")).toBe("NVIDIA GeForce GTX 1660");
    expect(gpuName("intel-uhd-graphics-630-d3d11-win10")).toBe("Intel UHD Graphics 630");
    expect(gpuName("apple-m2-metal-macos14")).toBe("Apple M2");
  });

  it("offers countries by name in the window's language", () => {
    const russian = countryOptions("ru");
    expect(russian.find((country) => country.code === "DE")?.name).toBe("Германия");
    expect(russian.length).toBeGreaterThan(40);
  });
});
