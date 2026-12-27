/**
 * An outside seat's probe (h149, attack, faults): what a route bound at one project root is answered of a
 * session and a note that belong to another root on the same daemon.
 *
 * A Pi session folds its history at the first root and writes a session note there. The facade refuses the
 * session on a second root (`session_unresolved`, the cross-root message), and `eidnara_note` reads a note only
 * under its own project. Two reads of the context module stand outside both rules:
 *
 * - `mirror.pull` takes no route. It serves every row of the notes changefeed, whatever project wrote it, to any
 *   bound route, also to one bound under a session id of its own.
 * - `session.status` (and with it `transform.boundary`) checks that the request names the route's own session and
 *   nothing of the root, so a route bound at the second root under the first root's session id is given the page
 *   of that session's history segments, and its `session.delete` removes the session's rows.
 *
 * Each test fails on a daemon with the fault. The route of the second root is opened with the client the plugins
 * use, as the fixture's own status probe opens it.
 */
import { describe, expect, it } from "bun:test";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

import {
    buildBinaries,
    CROSS_ROOT,
    noteCall,
    openPiSession,
    pluginModules,
    startFixture,
} from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { detectRustModePrereqs } from "../src/rust-runner/hermetic-host";

const active = detectRustModePrereqs().ok && detectPiPrereqs().ok;
const SESSION = "pi-first-root";
const NOTE = "Check the zorblaquin rollout before the release.";

/** A daemon whose store holds a folded session, that session opened in Pi at the first root, and a note of it. */
async function firstRootWithNote() {
    const fixture = await startFixture(await buildBinaries(), [SESSION]);
    const rootA = join(fixture.root, "a", "proj");
    const rootB = join(fixture.root, "b", "proj");
    mkdirSync(rootB, { recursive: true });
    const { transport } = await pluginModules();
    const client = transport.createHostModuleClient(fixture.stack.connectionFile);
    const first = await openPiSession(fixture.root, fixture.stack, SESSION, rootA);
    const close = async () => {
        await first.close().catch(() => undefined);
        client.disconnect();
        await fixture.stack.stop();
    };
    try {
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
        await expect(noteCall(client, SESSION, rootB)).rejects.toThrow(CROSS_ROOT);
        return { stack: fixture.stack, rootA, rootB, close };
    } catch (error) {
        await close();
        throw error;
    }
}

describe.skipIf(!active)("a route of one project root and what another root holds", () => {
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

    it("is given no history segment of a session whose lineage is on the other root", async () => {
        const { stack, rootA, rootB, close } = await firstRootWithNote();
        try {
            const page = { method: "session.status", include_history_segments_after_seq: -1 };
            // The control: the first root's own route is given the session's segments.
            const own = await stack.contextRequest(
                { project_root: rootA, harness: "pi", session: SESSION },
                { ...page, session_id: SESSION },
            );
            expect((own.history_segments as unknown[]).length).toBeGreaterThan(0);
            const other = await stack
                .contextRequest(
                    { project_root: rootB, harness: "pi", session: SESSION },
                    { ...page, session_id: SESSION },
                )
                .catch(() => ({}) as Record<string, unknown>);
            const segments = (other.history_segments as unknown[] | undefined) ?? [];
            expect(segments.length).toBe(0);
        } finally {
            await close();
        }
    }, 300_000);

    it("deletes no session whose lineage is on the other root", async () => {
        const { stack, rootA, rootB, close } = await firstRootWithNote();
        try {
            const own = { project_root: rootA, harness: "pi", session: SESSION };
            const segments = async () =>
                (await stack.contextRequest(own, { method: "session.status", session_id: SESSION }))
                    .history_segment_count;
            const before = await segments();
            expect(before).toBeGreaterThan(0);
            await stack
                .contextRequest(
                    { project_root: rootB, harness: "pi", session: SESSION },
                    { method: "session.delete", session_id: SESSION },
                )
                .catch(() => undefined);
            expect(await segments()).toBe(before);
        } finally {
            await close();
        }
    }, 300_000);
});
