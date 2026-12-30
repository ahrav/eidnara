/**
 * The deletion of an OpenCode session that began in a folder of a checkout under an earlier release, which kept it under
 * the folder's own key (#2384). A folder is such a root of its own until its checkout gets a `.git`, so each session here
 * begins ahead of `git init` and is deleted behind it. The daemon deletes a session only at a root that keeps it, so a
 * plugin that sends the deletion to the checkout's root alone fails both tests.
 */
import { Database } from "bun:sqlite";
import { describe, expect, it } from "bun:test";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { startOpenCode } from "../src/corpus-sessions/harnesses";
import { waitFor } from "../src/harness-primitives";
import { RustTestHarness } from "../src/rust-harness";

const prereqs = RustTestHarness.detectPrereqs();
type Harness = Awaited<ReturnType<typeof startOpenCode>>;

/** How many rows of the daemon's memory store are the session's, over every table that names sessions. */
function storedRows(h: Harness, sessionId: string): number {
    const db = new Database(join(h.env.dataDir, "eidnara", "context", "store.db"), {
        readonly: true,
    });
    try {
        const tables = db
            .query<{ name: string }, []>(
                "SELECT m.name FROM sqlite_master m JOIN pragma_table_info(m.name) c WHERE m.type = 'table' AND c.name = 'session_id'",
            )
            .all();
        return tables
            .map(({ name }) =>
                db
                    .query<{ rows: number }, [string]>(
                        `SELECT COUNT(*) AS rows FROM "${name}" WHERE session_id = ?`,
                    )
                    .get(sessionId),
            )
            .reduce((sum, row) => sum + (row?.rows ?? 0), 0);
    } finally {
        db.close();
    }
}

/** What the daemon keeps of the session: rows of its history, and live captures of its messages in any project. */
async function kept(h: Harness, sessionId: string): Promise<{ rows: number; captures: number }> {
    await h.host.settledSourceCapture();
    const captures = (await h.host.liveSourceDescriptors()).filter(({ identity }) =>
        Object.values(identity).includes(sessionId),
    );
    return { rows: storedRows(h, sessionId), captures: captures.length };
}

async function deletedWhole(continues: boolean): Promise<void> {
    const h = await startOpenCode(true);
    try {
        const folder = join(h.env.workdir, "docs", "plans");
        mkdirSync(folder, { recursive: true });
        const sessionId = await h.createSession(folder);
        await h.sendPrompt(sessionId, "Name every temporary file with the prefix zq17.");
        const before = await kept(h, sessionId);
        expect(before.rows).toBeGreaterThan(0);
        expect(before.captures).toBeGreaterThan(0);

        mkdirSync(join(h.env.workdir, ".git"));
        await h.restart();
        if (continues) {
            await h.sendPrompt(sessionId, "Go on under the checkout's root.");
            expect((await kept(h, sessionId)).captures).toBeGreaterThan(before.captures);
        }
        const session = h.client.session as unknown as {
            delete(request: { path: { id: string } }): Promise<{ error?: unknown }>;
        };
        const { error } = await session.delete({ path: { id: sessionId } });
        expect(error).toBeUndefined();
        let left = await kept(h, sessionId);
        await waitFor(
            "nothing of the session left",
            async () => {
                left = await kept(h, sessionId);
                return (left.rows === 0 && left.captures === 0) || undefined;
            },
            30_000,
            () => JSON.stringify(left),
        );
    } finally {
        await h.dispose();
    }
}

describe.skipIf(!prereqs.ok)("an OpenCode session that began under its folder's own key", () => {
    it("leaves no stored history and no captured message once it is deleted", async () => {
        await deletedWhole(false);
    }, 600_000);

    it("leaves none either where it went on under the checkout's root", async () => {
        await deletedWhole(true);
    }, 600_000);
});
