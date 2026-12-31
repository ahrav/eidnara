import { afterEach, expect, onTestFinished, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { RouteHandle } from "@eidnara/opencode/shared/host-client";
import { readRouteAnswer } from "@eidnara/opencode/shared/host-client/route-answer";
import { WIRE_DIGEST } from "@eidnara/opencode/shared/host-lifecycle/compatibility";
import { projectMemoryLine } from "./project-memory";
import type { ReviewConnection } from "./review";

const configHome = process.env.XDG_CONFIG_HOME;
afterEach(() => {
    if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
    else process.env.XDG_CONFIG_HOME = configHome;
});

/**
 * The line in a directory below a checkout's root, where the root's file holds `text`, the directory's own `own` and the
 * user's `user`, over a daemon whose answer to the open holds `memory_off`.
 */
async function lineOf(
    text: string,
    memory_off?: Record<string, string>,
    { user = "{}", own = "{}", wireDigest = WIRE_DIGEST as string | null, isGone = false } = {},
) {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-project-memory-")));
    onTestFinished(() => rmSync(root, { recursive: true, force: true }));
    const project = join(root, "checkout/packages/one");
    mkdirSync(join(root, "checkout/.git"), { recursive: true });
    process.env.XDG_CONFIG_HOME = join(root, "config");
    mkdirSync(join(root, "config/eidnara"), { recursive: true });
    writeFileSync(join(root, "config/eidnara/eidnara.jsonc"), user);
    mkdirSync(join(project, ".eidnara"), { recursive: true });
    mkdirSync(join(root, "data"), { mode: 0o700 });
    writeFileSync(join(project, ".eidnara/eidnara.jsonc"), own);
    mkdirSync(join(root, "checkout/.eidnara"));
    writeFileSync(join(root, "checkout/.eidnara/eidnara.jsonc"), text);
    const opened: unknown[] = [];
    let closed = 0;
    const connection = {
        authenticated: isGone ? null : { daemonVer: "test", daemonId: Uint8Array.of(1) },
        hostStatus: async () => ({ health: "ok", metrics: {}, wireDigest }),
        routeOpen: async (...[target, identity]: Parameters<ReviewConnection["routeOpen"]>) => {
            opened.push(target, identity);
            return new RouteHandle(1, 1, readRouteAnswer({ memory_off }));
        },
        closeAsync: async () => void closed++,
    } as unknown as ReviewConnection;
    const line = await projectMemoryLine({
        connect: async () => connection,
        cwd: () => project,
        env: { XDG_DATA_HOME: join(root, "data") },
    }).catch((error: Error) => error.message);
    // It observes: one route of the harness `cli`, and no request over it.
    const route = [
        { kind: "tool_provider", module_id: "context" },
        { project_root: project, harness: "cli" },
    ];
    expect(opened).toMatchObject(wireDigest === WIRE_DIGEST && !isGone ? route : []);
    expect(closed).toBe(1);
    return { line, root };
}

test("the project's memory is told in each of the four states, by the daemon's answer and then by the file", async () => {
    const file = "eidnara.jsonc";
    const { line: on } = await lineOf("{}");
    expect(on).toBe("Memory is on for this project, by its configuration files.");
    for (const [cause, says] of [
        ["switch", "memory.enabled counts as false in the project's file eidnara.jsonc"],
        ["unread_file", "Eidnara cannot read the project's file eidnara.jsonc"],
    ] as const) {
        // The answer decides: the file can have changed since the plugin's load.
        for (const text of ["{}", "["]) {
            const { line } = await lineOf(text, { cause, tier: "project", file });
            expect(line).toStartWith(`Memory is off for this project: ${says}`);
            expect(line).toContain("a new session reads the file again");
        }
    }
    // The plugins refuse this file, and the daemon has answered all the same.
    expect((await lineOf('{ "no_such_key": 1 }')).line).toBe(on);
    const earlier = await lineOf("[");
    for (const part of [
        `${earlier.root}/checkout/.eidnara/eidnara.jsonc gives no JSON object`,
        "The daemon reads memory as on by the version of the file that it accepted earlier",
        "a plugin's new session reads it as off",
    ])
        expect(earlier.line).toContain(part);
    // A plugin's session in the directory goes by the root's file, and so not by this one.
    expect((await lineOf("{}", undefined, { own: "[" })).line).toBe(on);
    // The daemon can have been started under another configuration home, and then never read this file.
    const byUser = await lineOf("{}", undefined, { user: "[" });
    expect(byUser.line).toContain(
        `${byUser.root}/config/eidnara/eidnara.jsonc gives no JSON object`,
    );
    expect(byUser.line).toContain(
        "or by the file of another configuration home; a plugin's new session",
    );
});

test("no route is opened on a daemon of another build or on one that is gone, which another can have replaced", async () => {
    for (const daemon of [{ wireDigest: "0".repeat(64) }, { wireDigest: null }, { isGone: true }])
        expect((await lineOf("{}", undefined, daemon)).line).toBe(
            "the daemon is gone or of another build",
        );
});
