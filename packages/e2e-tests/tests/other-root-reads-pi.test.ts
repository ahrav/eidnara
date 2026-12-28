/**
 * What a route bound at one project root is given of a note that another root on the same daemon holds.
 *
 * A Pi session runs at a first root and writes a note there. A route bound at a second root, under a session id of its
 * own, sends `mirror.pull`. An answer that holds the note's text fails the test, as that of a daemon which answers the
 * name with a page of the notes changefeed does; a call that is refused or that fails passes it. That the daemon
 * answers the name as an unknown method is the check of its unit test
 * `mirror_pull_is_answered_as_an_unknown_method_and_gives_no_note`.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";

import {
    type Binaries,
    buildBinaries,
    CROSS_ROOT,
    noteCall,
    openPiSession,
    pluginModules,
    startFixture,
} from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { detectRustModePrereqs } from "../src/rust-runner/hermetic-host";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
const active = rust.ok && pi.ok;
const SESSION = "pi-first-root";
const NOTE = "Check the zorblaquin rollout before the release.";
const REFUSAL = { kind: "terminal", code: "session_unresolved", message: CROSS_ROOT };

let binaries: Binaries;
const roots: string[] = [];

/** A daemon whose store holds a folded session, that session opened in Pi at the first root, and a note of it. */
async function firstRootWithNote() {
    const fixture = await startFixture(binaries, [SESSION]);
    roots.push(fixture.root);
    const rootA = join(fixture.root, "a", "proj");
    const rootB = join(fixture.root, "b", "proj");
    mkdirSync(rootB, { recursive: true });
    let first: Awaited<ReturnType<typeof openPiSession>> | undefined;
    let disconnect = () => {};
    const close = async () => {
        await first?.close().catch(() => undefined);
        disconnect();
        await fixture.stack.stop();
    };
    try {
        const { transport } = await pluginModules();
        const client = transport.createHostModuleClient(fixture.stack.connectionFile);
        disconnect = () => client.disconnect();
        first = await openPiSession(fixture.root, fixture.stack, SESSION, rootA);
        // The first pass forms the session's lineage on the first root.
        await first.harness.session.prompt("in the first project");
        await client.call({
            sessionId: SESSION,
            projectRoot: rootA,
            method: "eidnara_note",
            body: { name: "eidnara_note", arguments: { action: "write", content: NOTE } },
        });
        // The controls: the first root reads its note, and the facade refuses the session on the second root.
        expect(JSON.stringify(await noteCall(client, SESSION, rootA))).toContain(NOTE);
        await expect(noteCall(client, SESSION, rootB)).rejects.toMatchObject(REFUSAL);
        const note = async () => JSON.stringify(await noteCall(client, SESSION, rootA));
        return { stack: fixture.stack, rootA, rootB, note, close };
    } catch (error) {
        await close();
        throw error;
    }
}

describe.skipIf(!active)("a route of one project root and what another root holds", () => {
    beforeAll(async () => {
        binaries = await buildBinaries();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
    });

    it("is given no note of the other root through mirror.pull", async () => {
        const { stack, rootB, close } = await firstRootWithNote();
        try {
            const second = { project_root: rootB, harness: "pi", session: "pi-second-root" };
            const pulled = await stack
                .contextRequest(second, {
                    method: "mirror.pull",
                    domain: "notes",
                    session_id: second.session,
                })
                // A refusal gives the route nothing, which is what the test asks for.
                .catch(() => ({}));
            expect(JSON.stringify(pulled)).not.toContain(NOTE);
        } finally {
            await close();
        }
    }, 300_000);
});

describe.skipIf(active || !PI_REQUIRED)("prerequisites of the two-root tests", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(active, `${rust.skipReason ?? ""} ${pi.skipReason ?? ""}`).toBe(true);
    });
});
