import { OpenCodeAdapter } from "./opencode";
import { PiAdapter } from "./pi";
import type { HarnessAdapter, HarnessKind } from "./types";

export type { HarnessAdapter, HarnessKind } from "./types";
export { OpenCodeAdapter, PiAdapter };

const ALL: HarnessAdapter[] = [new OpenCodeAdapter(), new PiAdapter()];

/* */
export function getAdapter(kind: HarnessKind): HarnessAdapter {
    const found = ALL.find((a) => a.kind === kind);
    if (!found) throw new Error(`Unknown harness: ${kind}`);
    return found;
}

/* */
export function getInstalledAdapters(): HarnessAdapter[] {
    return ALL.filter((a) => a.isInstalled());
}
