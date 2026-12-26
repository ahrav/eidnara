import { afterEach, describe, expect, it } from "bun:test";

import {
    materialize,
    needsAnUnprivilegedReader,
    pluginReading,
    pluginShouldRead,
    rows,
} from "@eidnara/opencode/config/__tests__/memory-switch-cases";
import { loadPiConfigDetailed } from "./index";

describe("memory switch cases", () => {
    const home = process.env.HOME;
    const configHome = process.env.XDG_CONFIG_HOME;
    afterEach(() => {
        process.env.HOME = home;
        if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
        else process.env.XDG_CONFIG_HOME = configHome;
    });

    it("the Pi loader reads every row as the daemon's record has it, or as its named difference says", () => {
        expect(rows.length).toBeGreaterThan(0);
        for (const row of rows) {
            if (process.getuid?.() === 0 && needsAnUnprivilegedReader(row)) continue;
            const placed = materialize(row);
            try {
                process.env.XDG_CONFIG_HOME = placed.configHome;
                const reading = pluginReading(() => loadPiConfigDetailed({ cwd: placed.project }));
                expect({ name: row.name, reading }).toEqual({
                    name: row.name,
                    reading: pluginShouldRead(row.name),
                });
            } finally {
                placed.remove();
            }
        }
    });
});
