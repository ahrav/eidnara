import { afterEach, describe, expect, it } from "bun:test";

import {
    daemonReads,
    materialize,
    needsAnUnprivilegedReader,
    PLUGIN_DIFFERS,
    pluginReading,
    pluginShouldRead,
    rows,
} from "./__tests__/memory-switch-cases";
import { loadPluginConfigDetailed } from "./index";

describe("memory switch cases", () => {
    const home = process.env.HOME;
    const configHome = process.env.XDG_CONFIG_HOME;
    afterEach(() => {
        process.env.HOME = home;
        if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
        else process.env.XDG_CONFIG_HOME = configHome;
    });

    it("the loader reads every row as the daemon's record has it, or as its named difference says", () => {
        expect(rows.length).toBeGreaterThan(0);
        for (const row of rows) {
            if (process.getuid?.() === 0 && needsAnUnprivilegedReader(row)) continue;
            const placed = materialize(row);
            try {
                process.env.XDG_CONFIG_HOME = placed.configHome;
                const reading = pluginReading(() => loadPluginConfigDetailed(placed.project));
                expect({ name: row.name, reading }).toEqual({
                    name: row.name,
                    reading: pluginShouldRead(row.name),
                });
            } finally {
                placed.remove();
            }
        }
    });

    it("every named difference is a row of the table and differs from the daemon's record", () => {
        const named = PLUGIN_DIFFERS.flatMap((entry) => entry.rows);
        expect(new Set(named).size).toBe(named.length);
        for (const name of named) {
            expect({
                name,
                same: Bun.deepEquals(pluginShouldRead(name), daemonReads.get(name)),
            }).toEqual({
                name,
                same: false,
            });
        }
        expect(rows.map((row) => row.name).sort()).toEqual([...daemonReads.keys()].sort());
    });
});
