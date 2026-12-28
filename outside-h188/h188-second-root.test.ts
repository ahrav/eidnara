/**
 * The outside seat h188's driver, no part of the product: what a route at a second project root does to a Pi session
 * with folded history at a first root, under the same session id.
 *
 * It stands on the tree's own end-to-end stack, as `tests/other-root-reads-pi.test.ts` does: the direct-host fixture
 * over a store seeded with a folded session, that session opened in a Pi agent session with the built Pi extension at
 * the first root, and routes of the stack's own client at the second root. It prints one line a step, `H188-E2E`, and
 * appends it to the file that `H188_E2E_OUT` names. It asserts nothing of an answer.
 *
 * Run, from `packages/e2e-tests`, with the plugins built and Node.js 24 first on `PATH`:
 *   cp ../../outside-h188/h188-second-root.test.ts tests/
 *   EIDNARA_H188_PASS_RULE=off H188_E2E_OUT=/path/e2e.txt bun test tests/h188-second-root.test.ts --timeout 900000
 */
import { expect, it } from "bun:test";
import { appendFileSync, mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";

import { buildBinaries, openPiSession, startFixture } from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { detectRustModePrereqs } from "../src/rust-runner/hermetic-host";

const SESSION = "pi-first-root";
const OUT = process.env.H188_E2E_OUT;
const MODE = process.env.EIDNARA_H188_PASS_RULE ?? "rule";

function say(line: string) {
    console.log(`H188-E2E [${MODE}] ${line}`);
    if (OUT) appendFileSync(OUT, `[${MODE}] ${line}\n`);
}

it("a second root's calls on a folded Pi session of a first root", async () => {
    const rust = detectRustModePrereqs();
    const pi = detectPiPrereqs();
    expect(`${rust.skipReason ?? ""}${pi.skipReason ?? ""}`).toBe("");
    const binaries = await buildBinaries();
    const fixture = await startFixture(binaries, [SESSION]);
    const rootA = join(fixture.root, "a", "proj");
    const rootB = join(fixture.root, "b", "proj");
    mkdirSync(rootB, { recursive: true });
    const first = await openPiSession(fixture.root, fixture.stack, SESSION, rootA);
    const own = { project_root: rootA, harness: "pi", session: SESSION };
    const other = { project_root: rootB, harness: "pi", session: SESSION };
    const ask = async (identity: typeof own, body: Record<string, unknown>) => {
        try {
            return await fixture.stack.contextRequest(identity, body);
        } catch (error) {
            const refused = error as { code?: string; message?: string };
            return { h188_refused: `${refused.code}: ${refused.message}`.slice(0, 160) };
        }
    };
    const brief = (answer: Record<string, unknown>) => JSON.stringify(answer).slice(0, 220);
    const status = { method: "session.status", session_id: SESSION, include_history_segments_after_seq: -1 };
    const held = async (identity: typeof own) => {
        const answer = await ask(identity, status);
        if (answer.h188_refused) return `refused ${answer.h188_refused}`;
        const served = (answer.history_segments as { content: string }[] | undefined) ?? [];
        const bytes = served.reduce((sum, segment) => sum + segment.content.length, 0);
        return `history_segment_count=${answer.history_segment_count}, ${served.length} segment(s) served with ${bytes} characters of content, row_version=${answer.row_version}`;
    };
    try {
        // The first pass of the real Pi session forms the session's lineage on the first root.
        await first.harness.session.prompt("in the first project");
        say(`the first root's own status, behind a turn of its Pi session: ${await held(own)}`);
        say(`the second root's session.status, ahead of any pass: ${await held(other)}`);
        const todo = '[{"content":"mail the heron ledger to globex","status":"in_progress","priority":"high"}]';
        const set = { method: "todo_state.set", session_id: SESSION, state_json: todo, owner_message_id: "m1" };
        say(`the second root's todo_state.set, ahead of any pass: ${brief(await ask(other, set))}`);
        say(`the second root's session.flush, ahead of any pass: ${brief(await ask(other, { method: "session.flush", session_id: SESSION }))}`);
        say(`the first root's own status then: ${await held(own)}`);
        const message = { role: "user", content: "Please tidy the README headings.", timestamp: 1_700_000_000_000 };
        const pass = {
            kind: "transform",
            boundary: null,
            base_revision: "base-h188",
            serializer_profile: "pi",
            session_id: SESSION,
            render_config: "config-1",
            messages: [],
            native_messages: [{ type: "message", id: "9f8e7d6c", parentId: null, message }],
        };
        const passed = await ask(other, pass);
        const word = passed.h188_refused
            ? `refused ${passed.h188_refused}`
            : `status=${passed.status} committed=${passed.committed} action=${passed.action}`;
        say(`the second root's pass of another conversation (one Pi row of its own): ${word}`);
        say(`the first root's own status then: ${await held(own)}`);
        say(`the second root's session.status then: ${await held(other)}`);
        const deleted = await ask(other, { method: "session.delete", session_id: SESSION });
        say(`the second root's session.delete: ${brief(deleted)}`);
        say(`the first root's own status then: ${await held(own)}`);
    } finally {
        await first.close().catch(() => undefined);
        await fixture.stack.stop();
        rmSync(fixture.root, { recursive: true, force: true });
    }
}, 900_000);
