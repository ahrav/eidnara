import { afterEach, beforeEach, expect, it } from "bun:test";
import { mkdtempSync, rmSync, utimesSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadUserTierConfigText } from "@eidnara/opencode/config";
import { leaveLink, linkedSentence } from "@eidnara/opencode/testing/linked-directory";
import { layStore, storeLine } from "./__tests__/store-from-before";
import { pluginLinkText, storeFromBeforeText } from "./runner-copy";

const NAMES = ["XDG_DATA_HOME", "EIDNARA_TEST_DATA_DIR", "HOME", "NODE_ENV"] as const;
const saved = new Map<string, string | undefined>();
let root: string;

beforeEach(() => {
    for (const name of NAMES) saved.set(name, process.env[name]);
    root = mkdtempSync(join(tmpdir(), "eidnara-store-"));
});

afterEach(() => {
    for (const [name, value] of saved) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

const DEFAULTS = loadUserTierConfigText("/nowhere/eidnara.jsonc", "{}");

it("looks under the data root that a managed daemon takes, and under no other", () => {
    const home = layStore(join(root, "home", ".local", "share"), 9);
    const isolated = layStore(join(root, "isolated"), 12);
    const spelled = join(root, "spelled");
    layStore(spelled, 17);
    const look = (named: Partial<Record<(typeof NAMES)[number], string>>) => {
        for (const name of NAMES) delete process.env[name];
        Object.assign(process.env, { HOME: join(root, "home"), NODE_ENV: "production", ...named });
        return storeFromBeforeText(DEFAULTS);
    };
    expect(look({})).toBe(storeLine(home, 9));
    expect(look({ EIDNARA_TEST_DATA_DIR: join(root, "isolated") })).toBe(storeLine(isolated, 12));
    // The daemon refuses a root that goes up, wherever it leads.
    expect(look({ XDG_DATA_HOME: `${root}/isolated/../spelled` })).toBeUndefined();
});

it("names a link at each directory that a plugin makes, and none at what stands beside them", () => {
    process.env.XDG_DATA_HOME = root;
    const context = join(root, "eidnara", "context");
    leaveLink(join(context, "another"), join(root, "disk"));
    expect(pluginLinkText()).toBeUndefined();
    for (const name of [
        "opened-pi",
        "deletions",
        "model-context-limits",
        "notices",
        "rpc",
        "rpc/0123456789abcdef",
    ]) {
        const at = join(context, name);
        leaveLink(at, join(root, "disk"));
        expect(pluginLinkText()).toBe(linkedSentence(at));
        rmSync(at);
        expect(pluginLinkText()).toBeUndefined();
    }
});

it("names the day of the reader's own zone", () => {
    const store = layStore(root, 9);
    const stamp = new Date(Date.UTC(2026, 10, 9, 3));
    utimesSync(store, stamp, stamp);
    const script = `import { storeFromBeforeText } from "${join(import.meta.dir, "runner-copy.ts")}";
        console.log(storeFromBeforeText({ admission: { status: "admitted" }, config: {} }));`;
    const env = { ...process.env, XDG_DATA_HOME: root, TZ: "America/New_York" };
    const { stdout } = Bun.spawnSync([process.execPath, "-e", script], { env });
    expect(stdout.toString().trim()).toBe(storeLine(store, 8));
});

it("shows a path without its control characters, and whole", () => {
    const data = join(root, "a\nb".padEnd(200, "c"));
    const store = layStore(data, 9);
    process.env.XDG_DATA_HOME = data;
    expect(storeFromBeforeText(DEFAULTS)).toBe(storeLine(store.replace("\n", "\\n"), 9));
});
