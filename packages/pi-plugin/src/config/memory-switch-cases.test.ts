import { expect, it } from "bun:test";

import { misread } from "@eidnara/opencode/config/__tests__/memory-switch-cases";
import { loadPiConfigDetailed } from "./index";

it("the Pi loader reads every state as the daemon does, or as the plugins' named difference says", () => {
    expect(misread((cwd) => loadPiConfigDetailed({ cwd }))).toEqual([]);
});
