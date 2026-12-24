import { expect, test } from "vitest";
import { CHECK_SERVICES, serviceUrl } from "./check-service";

test("an address written by hand becomes a URL", () => {
  expect(serviceUrl(" ip.example.com/plain ")).toBe("https://ip.example.com/plain");
  expect(serviceUrl("http://192.0.2.1:8080")).toBe("http://192.0.2.1:8080/");
  for (const wrong of ["", "ipify", "ftp://ip.example.com", "two words.com"]) expect(serviceUrl(wrong), wrong).toBeNull();
});

test("the offered services are written as they are stored", () => {
  for (const { url } of CHECK_SERVICES) expect(serviceUrl(url)).toBe(url);
});
