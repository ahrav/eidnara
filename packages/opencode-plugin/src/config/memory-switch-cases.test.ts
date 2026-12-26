import { describe, expect, it } from "bun:test";

import { daemonReads, misread, PLUGIN_DIFFERS, states } from "./__tests__/memory-switch-cases";
import { loadPluginConfigDetailed } from "./index";

describe("memory switch cases", () => {
    it("the loader reads every state as the daemon does, or as its named difference says", () => {
        expect(misread(loadPluginConfigDetailed)).toEqual([]);
    });

    it("the record holds every state of the table, and every named difference is one and says why", () => {
        expect([...daemonReads.keys()]).toEqual(states.map(({ name }) => name));
        const named = PLUGIN_DIFFERS.flatMap(({ rows }) => rows);
        expect(named.filter((name, at) => named.indexOf(name) !== at)).toEqual([]);
        // An entry is stale in each member that it names and the daemon reads alike, and where it names none.
        const stale = PLUGIN_DIFFERS.flatMap(({ reads, rows }) =>
            rows.flatMap((name) => {
                const daemon = daemonReads.get(name);
                if (daemon === undefined) return [name];
                if (reads === "refused") return [];
                const members = Object.keys(reads) as Array<keyof typeof daemon>;
                if (members.length === 0) return [name];
                return members
                    .filter((member) => reads[member] === daemon[member])
                    .map((member) => `${name}: ${member}`);
            }),
        );
        expect(stale).toEqual([]);
        // An entry says why its difference stands.
        const unreasoned = PLUGIN_DIFFERS.filter(({ why }) => why.trim() === "");
        expect(unreasoned.flatMap(({ rows }) => rows)).toEqual([]);
    });
});
