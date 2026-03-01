import { describe, expect, it } from "vitest";
import { formatDateTime } from "@/utils/dateFormat";

describe("formatDateTime", () => {
  it("formats time with 24-hour clock", () => {
    const localDate = new Date(2026, 1, 28, 17, 5, 0);
    const timestampSeconds = Math.floor(localDate.getTime() / 1000).toString();

    const formatted = formatDateTime(timestampSeconds, "en-US");

    expect(formatted).toContain("17:05");
    expect(formatted).not.toMatch(/AM|PM/i);
  });

  it("uses 00 for midnight hour", () => {
    const localDate = new Date(2026, 1, 28, 0, 7, 0);
    const timestampSeconds = Math.floor(localDate.getTime() / 1000).toString();

    const formatted = formatDateTime(timestampSeconds, "en-US");

    expect(formatted).toContain("00:07");
    expect(formatted).not.toContain("24:07");
  });
});
