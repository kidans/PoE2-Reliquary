import { describe, expect, it } from "vitest";
// @ts-expect-error Node types are intentionally absent from the browser bundle.
import { existsSync } from "node:fs";
// @ts-expect-error Node types are intentionally absent from the browser bundle.
import { readFileSync } from "node:fs";
// @ts-expect-error Node types are intentionally absent from the browser bundle.
import { fileURLToPath } from "node:url";

const source = (relative: string) => readFileSync(fileURLToPath(new URL(relative, import.meta.url)), "utf8");
const exists = (relative: string) => existsSync(fileURLToPath(new URL(relative, import.meta.url)));

describe("temple side-panel layout contracts", () => {
  it("keeps destabilization controls grouped instead of loose inside the side card", () => {
    const view = source("./temple-view.ts");
    const css = source("./styles.css");

    expect(view).toContain("temple-destabilization-options");
    expect(view).toContain("temple-destabilization-status");
    expect(css).toContain(".temple-destabilization-options");
    expect(css).toContain(".temple-destabilization-status");
  });

  it("styles side cards without touching the center temple board shell", () => {
    const css = source("./styles.css");

    expect(css).toContain(".temple-save-card");
    expect(css).toContain(".temple-inspector-card");
    expect(css).toContain(".temple-destabilization-card");
    expect(css).toContain(".temple-board-shell");
  });

  it("keeps Atziri's Chamber on its own source icon instead of the Architect icon", () => {
    const data = source("./temple-data.ts");

    expect(data).toMatch(/architect:[\s\S]*IconArchitect\.webp/);
    expect(data).toMatch(/atziri_chamber:[\s\S]*IconAtziri\.webp/);
    expect(exists("../public/temple/icons/IconAtziri.webp")).toBe(true);
  });
});
