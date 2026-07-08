import { describe, expect, it } from "vitest";
import {
  createTempleLayout,
  setTempleManualTier,
  setTempleRoom,
  templeCellKey,
} from "./temple-engine";
import {
  isAtziriTempleAreaName,
  isVaalRuinsAreaName,
  templeCompactMeta,
  templeCompactTitle,
} from "./temple-line-mode";

describe("temple compact line mode", () => {
  it("activates from Vaal Ruins but not unrelated temple-like campaign areas", () => {
    expect(isVaalRuinsAreaName("Vaal Ruins")).toBe(true);
    expect(isVaalRuinsAreaName("The Vaal Ruins")).toBe(true);
    expect(isVaalRuinsAreaName("Temple of Chaos")).toBe(false);
  });

  it("clears the Vaal Ruins compact lock only for the actual Atziri temple", () => {
    expect(isAtziriTempleAreaName("Temple of Atzoatl")).toBe(true);
    expect(isAtziriTempleAreaName("The Temple of Atzoatl")).toBe(true);
    expect(isAtziriTempleAreaName("Sun Temple")).toBe(false);
  });

  it("summarizes the selected temple room for compact line mode", () => {
    const placed = setTempleRoom(createTempleLayout(), 3, 8, "bronzeworks");
    const layout = {
      ...setTempleManualTier(placed, 3, 8, 2),
      selectedCellKey: templeCellKey(3, 8),
    };

    expect(templeCompactTitle(layout)).toMatch(/^Temple planner \| \d+ rooms \| \d+ tier III$/);
    expect(templeCompactMeta(layout)).toContain("Smithy | T2 | reachable");
  });
});
