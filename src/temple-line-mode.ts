import { TEMPLE_ROOMS } from "./temple-data";
import {
  getTempleCellByKey,
  templeSummary,
  type TempleLayoutState,
} from "./temple-engine";

function normalizedAreaName(name: string | null | undefined) {
  return (name ?? "")
    .toLowerCase()
    .replace(/^the\s+/, "")
    .replace(/\s+/g, " ")
    .trim();
}

export function isVaalRuinsAreaName(name: string | null | undefined) {
  return normalizedAreaName(name) === "vaal ruins";
}

export function isAtziriTempleAreaName(name: string | null | undefined) {
  const normalized = normalizedAreaName(name);
  return normalized === "temple of atzoatl" || normalized === "the temple of atzoatl";
}

export function templeCompactTitle(layout: TempleLayoutState) {
  const summary = templeSummary(layout);
  return `Temple planner | ${summary.placed} rooms | ${summary.tier3} tier III`;
}

export function templeCompactMeta(layout: TempleLayoutState) {
  const selected = getTempleCellByKey(layout, layout.selectedCellKey);
  if (selected && selected.roomId !== "empty") {
    return `${TEMPLE_ROOMS[selected.roomId].name} | T${selected.tier} | ${selected.reachable ? "reachable" : "unlinked"}`;
  }
  return "Pick a room, then click a tile";
}
