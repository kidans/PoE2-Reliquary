export type NotesFilter = "pinned" | "today" | "scheduled" | "links" | "all";

export type NoteChecklistItem = {
  id: string;
  text: string;
  completed: boolean;
};

export type NoteTask = {
  id: string;
  title: string;
  url: string | null;
  dueAtEpochMs: number | null;
  pinned: boolean;
  completed: boolean;
  items: NoteChecklistItem[];
  createdAtEpochMs: number;
  updatedAtEpochMs: number;
};

export type NotesState = {
  version: 1;
  tasks: NoteTask[];
};

export type CreateNoteInput = {
  title: string;
  url?: string | null;
  dueAtEpochMs?: number | null;
  pinned?: boolean;
  checklistText?: string;
};

export const NOTES_STORAGE_KEY = "reliquary.notes.tasks.v1";

const DAY_MS = 86_400_000;

function fallbackId(prefix = "note") {
  return `${prefix}-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
}

function safeId(prefix = "note") {
  const cryptoApi = globalThis.crypto;
  if (cryptoApi && "randomUUID" in cryptoApi) {
    return `${prefix}-${cryptoApi.randomUUID()}`;
  }
  return fallbackId(prefix);
}

function normalizeUrl(url: string | null | undefined) {
  const trimmed = (url ?? "").trim();
  if (!trimmed) return null;
  if (/^https?:\/\//i.test(trimmed)) return trimmed;
  return `https://${trimmed}`;
}

function normalizeChecklist(text: string | null | undefined): NoteChecklistItem[] {
  return (text ?? "")
    .split(/\r?\n/)
    .map((line) => line.replace(/^[-*]\s*/, "").trim())
    .filter(Boolean)
    .map((line) => ({
      id: safeId("check"),
      text: line,
      completed: false,
    }));
}

function normalizeTask(raw: Partial<NoteTask>): NoteTask | null {
  const title = String(raw.title ?? "").trim();
  if (!title) return null;
  const now = Date.now();
  const due = Number(raw.dueAtEpochMs ?? 0);
  const created = Number(raw.createdAtEpochMs ?? now);
  const updated = Number(raw.updatedAtEpochMs ?? created);
  const items = Array.isArray(raw.items)
    ? raw.items
      .map((item) => ({
        id: String(item?.id || safeId("check")),
        text: String(item?.text ?? "").trim(),
        completed: Boolean(item?.completed),
      }))
      .filter((item) => item.text)
    : [];

  return {
    id: String(raw.id || safeId()),
    title,
    url: normalizeUrl(raw.url),
    dueAtEpochMs: Number.isFinite(due) && due > 0 ? due : null,
    pinned: Boolean(raw.pinned),
    completed: Boolean(raw.completed),
    items,
    createdAtEpochMs: Number.isFinite(created) ? created : now,
    updatedAtEpochMs: Number.isFinite(updated) ? updated : now,
  };
}

export function normalizeNotesState(raw: unknown): NotesState {
  if (!raw || typeof raw !== "object") {
    return { version: 1, tasks: [] };
  }
  const source = raw as Partial<NotesState>;
  const tasks = Array.isArray(source.tasks)
    ? source.tasks
      .map((task) => normalizeTask(task as Partial<NoteTask>))
      .filter((task): task is NoteTask => Boolean(task))
    : [];
  return { version: 1, tasks: sortNoteTasks(tasks) };
}

export function createNoteTask(input: CreateNoteInput, now = Date.now()): NoteTask | null {
  const title = input.title.trim();
  if (!title) return null;
  return {
    id: safeId(),
    title,
    url: normalizeUrl(input.url),
    dueAtEpochMs: input.dueAtEpochMs && input.dueAtEpochMs > 0 ? input.dueAtEpochMs : null,
    pinned: Boolean(input.pinned),
    completed: false,
    items: normalizeChecklist(input.checklistText),
    createdAtEpochMs: now,
    updatedAtEpochMs: now,
  };
}

export function addNoteTask(state: NotesState, task: NoteTask): NotesState {
  return { version: 1, tasks: sortNoteTasks([task, ...state.tasks]) };
}

export function deleteNoteTask(state: NotesState, id: string): NotesState {
  return { version: 1, tasks: state.tasks.filter((task) => task.id !== id) };
}

export function toggleNoteTask(state: NotesState, id: string, now = Date.now()): NotesState {
  return {
    version: 1,
    tasks: sortNoteTasks(state.tasks.map((task) =>
      task.id === id
        ? { ...task, completed: !task.completed, updatedAtEpochMs: now }
        : task,
    )),
  };
}

export function toggleNotePinned(state: NotesState, id: string, now = Date.now()): NotesState {
  return {
    version: 1,
    tasks: sortNoteTasks(state.tasks.map((task) =>
      task.id === id
        ? { ...task, pinned: !task.pinned, updatedAtEpochMs: now }
        : task,
    )),
  };
}

export function toggleChecklistItem(state: NotesState, taskId: string, itemId: string, now = Date.now()): NotesState {
  return {
    version: 1,
    tasks: sortNoteTasks(state.tasks.map((task) => {
      if (task.id !== taskId) return task;
      const items = task.items.map((item) =>
        item.id === itemId ? { ...item, completed: !item.completed } : item,
      );
      return {
        ...task,
        completed: items.length > 0 && items.every((item) => item.completed),
        updatedAtEpochMs: now,
        items,
      };
    })),
  };
}

export function visibleNotesForFilter(state: NotesState, filter: NotesFilter, now = Date.now()) {
  const startOfToday = new Date(now);
  startOfToday.setHours(0, 0, 0, 0);
  const todayStart = startOfToday.getTime();
  const tomorrowStart = todayStart + DAY_MS;

  return sortNoteTasks(state.tasks).filter((task) => {
    if (filter === "all") return true;
    if (filter === "pinned") return task.pinned;
    if (filter === "links") return Boolean(task.url);
    if (filter === "scheduled") return task.dueAtEpochMs !== null;
    if (filter === "today") {
      return task.dueAtEpochMs !== null
        && task.dueAtEpochMs >= todayStart
        && task.dueAtEpochMs < tomorrowStart;
    }
    return true;
  });
}

export function compactNotes(state: NotesState, now = Date.now()) {
  return sortNoteTasks(state.tasks)
    .filter((task) => !task.completed && task.pinned)
    .slice(0, 5);
}

export function dueLabel(task: NoteTask, now = Date.now()) {
  if (!task.dueAtEpochMs) return task.pinned ? "Pinned" : "";
  const delta = task.dueAtEpochMs - now;
  if (delta < 0) return "Overdue";
  if (delta < 60 * 60 * 1000) return `Due in ${Math.max(1, Math.round(delta / 60_000))}m`;
  if (delta < DAY_MS) return `Due in ${Math.max(1, Math.round(delta / 3_600_000))}h`;
  return new Date(task.dueAtEpochMs).toLocaleDateString(undefined, { month: "short", day: "numeric" });
}

function isDueSoon(task: NoteTask, now: number) {
  return task.dueAtEpochMs !== null && task.dueAtEpochMs >= now && task.dueAtEpochMs - now <= 60 * 60 * 1000;
}

function isOverdue(task: NoteTask, now: number) {
  return task.dueAtEpochMs !== null && task.dueAtEpochMs < now;
}

function sortNoteTasks(tasks: NoteTask[]) {
  return [...tasks].sort((a, b) => {
    if (a.completed !== b.completed) return a.completed ? 1 : -1;
    if (a.pinned !== b.pinned) return a.pinned ? -1 : 1;
    const aDue = a.dueAtEpochMs ?? Number.MAX_SAFE_INTEGER;
    const bDue = b.dueAtEpochMs ?? Number.MAX_SAFE_INTEGER;
    if (aDue !== bDue) return aDue - bDue;
    return b.updatedAtEpochMs - a.updatedAtEpochMs;
  });
}
