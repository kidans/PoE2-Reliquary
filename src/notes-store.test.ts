import { describe, expect, it } from "vitest";
import {
  addNoteTask,
  compactNotes,
  createNoteTask,
  normalizeNotesState,
  toggleChecklistItem,
  toggleNotePinned,
  toggleNoteTask,
  visibleNotesForFilter,
} from "./notes-store";

const now = new Date("2026-07-03T10:00:00Z").getTime();

describe("notes store", () => {
  it("normalizes malformed storage without keeping empty tasks", () => {
    const state = normalizeNotesState({
      version: 99,
      tasks: [
        { title: "  " },
        { id: "n1", title: "Boss route", url: "poe.ninja", pinned: true },
      ],
    });

    expect(state.version).toBe(1);
    expect(state.tasks).toHaveLength(1);
    expect(state.tasks[0].url).toBe("https://poe.ninja");
  });

  it("creates checklist tasks from newline text", () => {
    const task = createNoteTask({
      title: "Temple prep",
      checklistText: "- Check chambers\nBuy scarabs",
      pinned: true,
    }, now);

    expect(task?.items.map((item) => item.text)).toEqual(["Check chambers", "Buy scarabs"]);
    expect(task?.pinned).toBe(true);
  });

  it("filters pinned, today, scheduled, links, and all views", () => {
    const today = createNoteTask({ title: "Today", dueAtEpochMs: now + 60_000 }, now)!;
    const later = createNoteTask({ title: "Later", dueAtEpochMs: now + 3 * 86_400_000 }, now)!;
    const link = createNoteTask({ title: "Trade link", url: "https://pathofexile.com/trade" }, now)!;
    const pinned = createNoteTask({ title: "Pinned", pinned: true }, now)!;
    const state = [today, later, link, pinned].reduce((next, task) => addNoteTask(next, task), normalizeNotesState({}));

    expect(visibleNotesForFilter(state, "today", now).map((task) => task.title)).toEqual(["Today"]);
    expect(visibleNotesForFilter(state, "scheduled", now).map((task) => task.title)).toEqual(["Today", "Later"]);
    expect(visibleNotesForFilter(state, "links", now).map((task) => task.title)).toEqual(["Trade link"]);
    expect(visibleNotesForFilter(state, "pinned", now).map((task) => task.title)).toEqual(["Pinned"]);
    expect(visibleNotesForFilter(state, "all", now)).toHaveLength(4);
  });

  it("surfaces only pinned notes for compact line mode", () => {
    const pinned = createNoteTask({ title: "Pinned", pinned: true }, now)!;
    const dueSoon = createNoteTask({ title: "Due soon", dueAtEpochMs: now + 30 * 60_000 }, now)!;
    const later = createNoteTask({ title: "Later", dueAtEpochMs: now + 3 * 60 * 60_000 }, now)!;
    const state = [later, dueSoon, pinned].reduce((next, task) => addNoteTask(next, task), normalizeNotesState({}));

    expect(compactNotes(state, now).map((task) => task.title)).toEqual(["Pinned"]);
  });

  it("toggles task completion, pinning, and checklist items", () => {
    const task = createNoteTask({ title: "Checklist", checklistText: "One" }, now)!;
    const state = addNoteTask(normalizeNotesState({}), task);
    const pinned = toggleNotePinned(state, task.id, now + 1);
    const checked = toggleChecklistItem(pinned, task.id, task.items[0].id, now + 2);
    const reopened = toggleNoteTask(checked, task.id, now + 3);

    expect(pinned.tasks[0].pinned).toBe(true);
    expect(checked.tasks[0].items[0].completed).toBe(true);
    expect(checked.tasks[0].completed).toBe(true);
    expect(reopened.tasks[0].completed).toBe(false);
  });

  it("keeps checklist parents incomplete until every child line is checked", () => {
    const task = createNoteTask({ title: "Checklist", checklistText: "One\nTwo" }, now)!;
    const state = addNoteTask(normalizeNotesState({}), task);
    const oneChecked = toggleChecklistItem(state, task.id, task.items[0].id, now + 1);
    const allChecked = toggleChecklistItem(oneChecked, task.id, task.items[1].id, now + 2);

    expect(oneChecked.tasks[0].completed).toBe(false);
    expect(allChecked.tasks[0].completed).toBe(true);
  });
});
