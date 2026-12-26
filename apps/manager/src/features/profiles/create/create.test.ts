import { describe, expect, it } from "vitest";
import { countryOptions, gpuName } from "./describe";

describe("describe", () => {
  it("names a graphics card from its set", () => {
    expect(gpuName("nvidia-geforce-gtx-1660-d3d11-win11")).toBe("NVIDIA GeForce GTX 1660");
    expect(gpuName("intel-uhd-graphics-630-d3d11-win10")).toBe("Intel UHD Graphics 630");
    expect(gpuName("apple-m2-metal-macos14")).toBe("Apple M2");
    expect(gpuName("this-computer/intel-r-uhd-graphics-620-1a2b3c4d")).toBe("Intel UHD Graphics 620");
    expect(gpuName("this-computer/amd-radeon-tm-graphics-0fd38a11")).toBe("AMD Radeon Graphics");
    expect(gpuName("this-computer/nvidia-geforce-rtx-3050-2507-1a2b3c4d")).toBe("NVIDIA GeForce RTX 3050");
    expect(gpuName("nvidia-geforce-gtx-1650-1f82-d3d11-win11")).toBe("NVIDIA GeForce GTX 1650");
    expect(gpuName("nvidia-geforce-rtx-2060-super-1f06-d3d11-win11")).toBe("NVIDIA GeForce RTX 2060 SUPER");
    expect(gpuName("nvidia-geforce-rtx-2060-with-max-q-design-1f12-d3d11-win11")).toBe("NVIDIA GeForce RTX 2060 with Max-Q Design");
  });

  it("offers countries by name in the window's language", () => {
    const russian = countryOptions("ru");
    expect(russian.find((country) => country.code === "DE")?.name).toBe("Германия");
    expect(russian.length).toBeGreaterThan(40);
  });
});
