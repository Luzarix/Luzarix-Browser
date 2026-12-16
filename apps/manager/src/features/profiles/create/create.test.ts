import { describe, expect, it } from "vitest";
import { countryOptions, gpuName } from "./describe";
import { proxyUrl, readProxyLines, readTags } from "./proxy-lines";

describe("proxy lines", () => {
  it("reads URLs and host:port forms", () => {
    expect(proxyUrl("socks5://u:p@10.0.0.1:1080", "http")).toBe("socks5://u:p@10.0.0.1:1080");
    expect(proxyUrl(" 10.0.0.2:8080 ", "http")).toBe("http://10.0.0.2:8080");
    expect(proxyUrl("10.0.0.9:9000:user:p@ss", "socks5")).toBe("socks5://user:p%40ss@10.0.0.9:9000");
  });

  it("rejects what is not a proxy", () => {
    expect(proxyUrl("ftp://10.0.0.1:21", "http")).toBeNull();
    expect(proxyUrl("10.0.0.1", "http")).toBeNull();
    expect(proxyUrl("10.0.0.1:99999", "http")).toBeNull();
    expect(proxyUrl("10.0.0.1:80:user", "http")).toBeNull();
  });

  it("numbers the rejected lines and skips empty ones", () => {
    const lines = readProxyLines("10.0.0.1:80\n\nnot a proxy\r\nsocks5://10.0.0.3:1080", "https");
    expect(lines.urls).toEqual(["https://10.0.0.1:80", "socks5://10.0.0.3:1080"]);
    expect(lines.rejected).toEqual([3]);
  });

  it("reads tags typed with commas", () => {
    expect(readTags(" eu, shop ,,eu ")).toEqual(["eu", "shop"]);
  });
});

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
