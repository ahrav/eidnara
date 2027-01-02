import { afterEach, beforeEach, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { goByInstallation, settleDefaults } from "../shared/earlier-installation";
import { MAX_NOTICE_WORDS, wordsIn } from "../shared/notice-limit";
import { daemonHasRun } from "../testing/earlier-installation";
import { isolateEnv } from "../testing/plugin-server";
import { loadSessionConfigDetailed } from "./index";
import { keptDefaultsLines, keptDefaultsNotice } from "./kept-defaults";

let root = "";
let restore = () => {};
const at = (...names: string[]) => join(root, ...names);

beforeEach(() => {
    root = realpathSync(mkdtempSync(join(tmpdir(), "kept-defaults-")));
    restore = isolateEnv(["HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME"]);
    process.env.HOME = at("home");
    process.env.XDG_CONFIG_HOME = at("config");
    process.env.XDG_DATA_HOME = at("data");
    for (const dir of ["home", "config/eidnara", "data", "project/.git", "project/.eidnara"])
        mkdirSync(at(dir), { recursive: true });
});

afterEach(() => {
    restore();
    rmSync(root, { recursive: true, force: true });
});

/** A start of the release "b". */
function start(): void {
    goByInstallation(() => "b");
    settleDefaults();
}

const ALL = ["memory.auto_search.enabled", "temporal_awareness", "todowrite.enabled"];
/** What the loader reads of the three in the project, and which of them it says it keeps. */
function reads(user?: string, project?: string) {
    if (user !== undefined) writeFileSync(at("config/eidnara/eidnara.jsonc"), user);
    if (project !== undefined) writeFileSync(at("project/.eidnara/eidnara.jsonc"), project);
    const { memory, temporal_awareness, todowrite } = loadSessionConfigDetailed(
        at("project"),
    ).config;
    const on = [memory.auto_search.enabled, temporal_awareness, todowrite.enabled];
    return { on, kept: keptDefaultsLines(at("project")).map((line) => line.split(" ", 1)[0]) };
}

it("has the three off in a new installation, whatever daemon runs later", () => {
    start();
    daemonHasRun(at("data"), "b");
    start();
    expect(reads()).toEqual({ on: [false, false, false], kept: [] });
    expect(keptDefaultsNotice(at("project"))).toBeUndefined();
});

// Rejects an earlier installation that loses a default without a word, a kept default over a word of hers or of the project's,
// and a write into either file.
it.each([
    ["no settings file", undefined, undefined, [true, true, true], ALL],
    [
        "a file that names none",
        '{ "memory": { "auto_capture": false } }',
        undefined,
        [true, true, true],
        ALL,
    ],
    [
        "a block without the switch",
        '{ "memory": { "auto_search": { "score_threshold": 0.7 } }, "todowrite": { "overlay": false } }',
        undefined,
        [true, true, true],
        ALL,
    ],
    [
        "her own no to each",
        '{ "memory": { "auto_search": { "enabled": false } }, "temporal_awareness": false, "todowrite": { "enabled": false } }',
        undefined,
        [false, false, false],
        [],
    ],
    [
        "a project's no to one",
        "{}",
        '{ "temporal_awareness": false }',
        [true, false, true],
        [ALL[0], ALL[2]],
    ],
    [
        "her own yes to one",
        '{ "temporal_awareness": true }',
        undefined,
        [true, true, true],
        [ALL[0], ALL[2]],
    ],
    [
        "a memory that is no object",
        '{ "memory": false }',
        undefined,
        [false, true, true],
        [ALL[1], ALL[2]],
    ],
] as const)("keeps what an earlier installation had: %s", (_, user, project, on, kept) => {
    daemonHasRun(at("data"));
    start();
    const [config, own] = [at("config/eidnara"), at("project/.eidnara")];
    expect(reads(user, project)).toEqual({ on: [...on], kept: [...kept] });
    expect([readdirSync(config).length, readdirSync(own).length]).toEqual([
        user === undefined ? 0 : 1,
        project === undefined ? 0 : 1,
    ]);
});

it("says of each what it is, why, and what turns it off, in lines that a reader can copy", () => {
    daemonHasRun(at("data"));
    start();
    const file = at("config/eidnara/eidnara.jsonc");
    const lines = keptDefaultsLines(at("project"));
    expect(lines[0]).toBe(
        "memory.auto_search.enabled is true (the search hint): no settings file names it, and Eidnara ran here before this " +
            `became off in a new installation. To turn it off, put \`"memory": { "auto_search": { "enabled": false } }\` into ${file}`,
    );
    const off = lines.map((line) => /`(.*)`/.exec(line)?.[1]).join(", ");
    expect(reads(`{ ${off} }`)).toEqual({ on: [false, false, false], kept: [] });
});

it("names in the notice what is kept alone, within the words that a notice has", () => {
    daemonHasRun(at("data"));
    start();
    const whole = keptDefaultsNotice(at("project")) ?? "";
    expect(whole).toContain(
        "the search hint, the time markers and Pi's to-do list are off from this release on",
    );
    for (const key of ALL) expect(whole).toContain(key);
    expect(wordsIn(whole)).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
    reads('{ "temporal_awareness": true, "todowrite": { "enabled": false } }');
    expect(keptDefaultsNotice(at("project"))).toStartWith(
        "In a new installation the search hint is off from this release on.",
    );
});
