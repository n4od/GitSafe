import { describe, expect, it } from "vitest";
import { routeFromPath } from "@/lib/router";

describe("routeFromPath", () => {
  it("recognizes the dev gallery route", () => {
    expect(routeFromPath("/kitchen-sink")).toEqual({ name: "kitchen-sink" });
  });

  it("falls back to home for everything else", () => {
    expect(routeFromPath("/")).toEqual({ name: "home" });
    expect(routeFromPath("/repositories")).toEqual({ name: "home" });
  });
});
