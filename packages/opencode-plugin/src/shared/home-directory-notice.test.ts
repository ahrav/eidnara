import { afterEach, beforeEach, expect, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as first from "./home-directory-notice";

const ENV_KEYS = ["HOME", "XDG_CONFIG_HOME", "USERPROFILE"] as const;
const savedEnv: Record<string, string | undefined> = {};
const roots: string[] = [];

const WORDING = {
    effect: "Eidnara saves no project memory here",
    goal: "To save project memory here",
    harness: "Pi",
    reread: "run /reload",
};

const REASON =
    "this session started in your home directory, or in a directory whose nearest Git repository is your " +
    "home directory.";

beforeEach(() => {
    for (const key of ENV_KEYS) savedEnv[key] = process.env[key];
    first.__resetHomeDirectoryNoticeForTests();
});

afterEach(() => {
    for (const [key, value] of Object.entries(savedEnv)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    first.__resetHomeDirectoryNoticeForTests();
    for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

test.each([
    ["unset", undefined],
    ["relative", "relative-dir"],
])("with %s XDG_CONFIG_HOME and HOME the notice asks for an absolute launch setting and a restart", (_, value) => {
    for (const key of ENV_KEYS) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }

    const notice = first.homeDirectoryNotice(WORDING);

    expect(notice).toBe(
        `Eidnara saves no project memory here: ${REASON} No user config is read here, because neither ` +
            "XDG_CONFIG_HOME nor HOME is an absolute path. To save project memory here, set XDG_CONFIG_HOME " +
            'to an absolute directory, set "allow_home_project": true in eidnara/eidnara.jsonc under it ' +
            "(project config cannot set it), then restart Pi with that XDG_CONFIG_HOME.",
    );
    expect(notice).not.toContain("/reload");
});

test("names the user config file in its display-escaped form and the harness's reread step", () => {
    const root = mkdtempSync(join(tmpdir(), "eidnara-home-notice-"));
    roots.push(root);
    process.env.XDG_CONFIG_HOME = join(root, 'x"\u202ey');

    const notice = first.homeDirectoryNotice({
        ...WORDING,
        detail: "A detail sentence.",
    });

    expect(notice).toBe(
        `Eidnara saves no project memory here: ${REASON} A detail sentence. To save project memory here, ` +
            `set "allow_home_project": true in ${root}/x\\"\\u202ey/eidnara/eidnara.jsonc (project config ` +
            "cannot set it), then run /reload.",
    );
    expect(notice).not.toContain("\u202e");
});

test("a second module instance sees the first instance's claim", async () => {
    const second = (await import(
        `${import.meta.dir}/home-directory-notice.ts?second-instance`
    )) as typeof first;
    expect(second.claimHomeDirectoryNotice).not.toBe(first.claimHomeDirectoryNotice);

    expect(first.claimHomeDirectoryNotice()).toBe(true);
    expect(second.claimHomeDirectoryNotice()).toBe(false);
});
