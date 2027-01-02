import { afterEach, beforeEach, expect, it } from "bun:test";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { keepsEarlierDefaults } from "../config/schema/earlier-defaults";
import { daemonHasRun } from "../testing/earlier-installation";
import { isolateEnv } from "../testing/plugin-server";
import {
    goByInstallation,
    hasEarlierDefaultsToTell,
    settleDefaults,
    tellEarlierDefaults,
} from "./earlier-installation";

let root = "";
let restore = () => {};

beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "earlier-installation-"));
    restore = isolateEnv(["XDG_DATA_HOME"]);
    process.env.XDG_DATA_HOME = root;
});

afterEach(() => {
    restore();
    rmSync(root, { recursive: true, force: true });
});

const record = () => join(root, "eidnara/context/notices/defaults-settled.json");

function startOf(release: string | undefined): void {
    goByInstallation(() => release);
    settleDefaults();
}

// Rejects a start that takes its own release's daemon for an earlier one, and a later release that takes a user who began with
// this one for an older one.
it("takes no installation that began with this release for an earlier one, by a later release either", () => {
    startOf("b");
    daemonHasRun(root, "b");
    startOf("b");
    startOf("c");
    daemonHasRun(root, "c");
    startOf("c");
    expect([keepsEarlierDefaults(), hasEarlierDefaultsToTell()]).toEqual([false, false]);
});

it("takes one under which a daemon of another release has run for an earlier one, once and for all", () => {
    daemonHasRun(root, "a");
    startOf("b");
    const first = readFileSync(record(), "utf8");
    rmSync(join(root, "eidnara/lifecycle"), { recursive: true });
    daemonHasRun(root, "b");
    startOf("b");
    expect(readFileSync(record(), "utf8")).toBe(first);
    expect([keepsEarlierDefaults(), hasEarlierDefaultsToTell()]).toEqual([true, true]);
});

it.each([
    ["a record deleted by hand beside this release's own copy", ["b"], "b", false],
    ["an earlier copy beside this release's own", ["a", "b"], "b", true],
    ["a copy, and no payload that tells whose it is", ["b"], undefined, true],
    ["no daemon's copy", [], "b", false],
] as const)("goes by %s", (_, releases, own, isEarlier) => {
    for (const release of releases) daemonHasRun(root, release);
    startOf(own);
    expect(keepsEarlierDefaults()).toBe(isEarlier);
});

// A start that was cut off leaves a copy under another name, and no daemon ran of it.
it("counts no unfinished copy", () => {
    mkdirSync(join(root, "eidnara/lifecycle/generations/tmp-0123456789abcdef"), {
        recursive: true,
    });
    startOf("b");
    expect(keepsEarlierDefaults()).toBe(false);
});

// Rejects a load of the configuration that ends at a data directory that it may not read, and one that takes her defaults away
// for it. Root passes every lookup.
it.skipIf(process.getuid?.() === 0)(
    "keeps what it had where the data directory cannot be read",
    () => {
        daemonHasRun(root, "a");
        chmodSync(join(root, "eidnara"), 0);
        try {
            startOf("b");
            expect(keepsEarlierDefaults()).toBe(true);
        } finally {
            chmodSync(join(root, "eidnara"), 0o700);
        }
        expect(existsSync(record())).toBe(false);
    },
);

it("answers a command that only looks without a record, and leaves none", () => {
    daemonHasRun(root, "a");
    goByInstallation(() => "b");
    expect([keepsEarlierDefaults(), hasEarlierDefaultsToTell()]).toEqual([true, false]);
    goByInstallation(() => "a");
    expect(keepsEarlierDefaults()).toBe(false);
    expect(existsSync(record())).toBe(false);
});

it("is told once, and not where nobody saw it", () => {
    daemonHasRun(root, "a");
    startOf("b");
    const shown: string[] = [];
    const tell = (isSeen: boolean) =>
        tellEarlierDefaults("yours", (notice) => {
            shown.push(notice);
            return isSeen;
        });
    expect([tell(false), hasEarlierDefaultsToTell()]).toEqual([false, true]);
    expect([tell(true), hasEarlierDefaultsToTell()]).toEqual([true, false]);
    expect(tell(true)).toBe(false);
    expect(shown).toEqual(["yours", "yours"]);
    expect(keepsEarlierDefaults()).toBe(true);
});
