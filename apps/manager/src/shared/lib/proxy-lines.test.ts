import { describe, expect, it } from "vitest";
import { partsUrl, plainLines, proxyUrl, readProxy, readProxyLines } from "./proxy-lines";

describe("one proxy", () => {
  it("reads URLs and host:port forms", () => {
    expect(proxyUrl("socks5://u:p@10.0.0.1:1080", "http")).toBe("socks5://u:p@10.0.0.1:1080");
    expect(proxyUrl(" 10.0.0.2:8080 ", "http")).toBe("http://10.0.0.2:8080");
    expect(proxyUrl("10.0.0.9:9000:user:p@ss", "socks5")).toBe("socks5://user:p%40ss@10.0.0.9:9000");
    expect(proxyUrl("[2001:db8::1]:1080:ann:pw", "socks5")).toBe("socks5://ann:pw@[2001:db8::1]:1080");
  });

  it("reads the order other sellers use", () => {
    const wanted = "http://ann:pw@10.0.0.4:8000";
    expect(proxyUrl("ann:pw@10.0.0.4:8000", "http")).toBe(wanted);
    expect(proxyUrl("ann:pw:10.0.0.4:8000", "http")).toBe(wanted);
    expect(proxyUrl("socks5h://10.0.0.4:8000", "http")).toBe("socks5://10.0.0.4:8000");
  });

  it("rejects what is not a proxy", () => {
    for (const line of ["ftp://10.0.0.1:21", "10.0.0.1", "10.0.0.1:99999", "10.0.0.1:0", "10.0.0.1:80:user", "not a proxy"]) {
      expect(proxyUrl(line, "http"), line).toBeNull();
    }
  });

  it("fills the fields of the form, special characters as they are", () => {
    expect(readProxy("http://ann%40home:p%3Aw@10.0.0.5:80", "socks5"))
      .toEqual({ protocol: "http", host: "10.0.0.5", port: "80", user: "ann@home", password: "p:w" });
    expect(readProxy("10.0.0.5:80:ann:50%25", "socks5")?.password).toBe("50%25");
  });

  it("writes the fields as a URL and back", () => {
    const parts = { protocol: "https" as const, host: "203.0.113.8", port: "443", user: "a:b", password: "p@s/s%" };
    const url = partsUrl(parts);
    expect(url).toBe("https://a%3Ab:p%40s%2Fs%25@203.0.113.8:443");
    expect(readProxy(url ?? "", "http")).toEqual(parts);
    expect(partsUrl({ ...parts, protocol: "socks4", user: "ann" })).toBe("socks4://ann@203.0.113.8:443");
    expect(partsUrl({ ...parts, port: "" })).toBeNull();
    expect(partsUrl({ ...parts, host: "two words" })).toBeNull();
  });
});

describe("a list of proxies", () => {
  it("numbers the rejected lines and skips empty ones and notes", () => {
    const lines = readProxyLines("10.0.0.1:80\n\nnot a proxy\r\n# mine\nsocks5://10.0.0.3:1080", "https");
    expect(lines.urls).toEqual(["https://10.0.0.1:80", "socks5://10.0.0.3:1080"]);
    expect(lines.rejected).toEqual([3]);
  });

  it("goes to the service line by line, the broken ones as they were written", () => {
    expect(plainLines("ann:pw:10.0.0.4:8000\nnot a proxy\n\n10.0.0.1:80", "http"))
      .toBe("http://ann:pw@10.0.0.4:8000\nnot a proxy\n\nhttp://10.0.0.1:80");
  });
});
