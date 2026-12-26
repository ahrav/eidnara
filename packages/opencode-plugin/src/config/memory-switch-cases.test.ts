import { describe, expect, it } from "bun:test";

import {
    daemonReads,
    misread,
    PLUGIN_DIFFERS,
    pluginShouldRead,
    states,
} from "./__tests__/memory-switch-cases";
import { loadPluginConfigDetailed } from "./index";

describe("memory switch cases", () => {
    it("the loader reads every state as the daemon does, or as its named difference says", () => {
        expect(misread(loadPluginConfigDetailed)).toEqual([]);
    });

    it("the record holds every state of the table, and every named difference is one", () => {
        expect([...daemonReads.keys()]).toEqual(states.map(({ name }) => name));
        const named = PLUGIN_DIFFERS.flatMap(({ rows }) => rows);
        expect(named.filter((name, at) => named.indexOf(name) !== at)).toEqual([]);
        const same = (name: string) =>
            Bun.deepEquals(pluginShouldRead(name), daemonReads.get(name));
        expect(named.filter((name) => !daemonReads.has(name) || same(name))).toEqual([]);
    });
});
