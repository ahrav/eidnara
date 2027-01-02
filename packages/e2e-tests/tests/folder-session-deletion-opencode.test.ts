/**
 * The deletion of an OpenCode session that began in a folder of a checkout under an earlier release, which kept it under
 * the folder's own key (#2384). A folder is such a root of its own until its checkout gets a `.git`, so each session here
 * begins ahead of `git init` and is deleted behind it. The daemon deletes a session only at a root that keeps it, so a
 * plugin that sends the deletion to the checkout's root alone fails each test. In the last one the checkout loses its
 * `.git`, and a plugin fails that goes by what the folders show at the deletion.
 */
import { Database } from "bun:sqlite";
import { describe, expect, it } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, realpathSync, rmdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { startOpenCode } from "../src/corpus-sessions/harnesses";
import { waitFor } from "../src/harness-primitives";
import { RustTestHarness } from "../src/rust-harness";

const prereqs = RustTestHarness.detectPrereqs();
const digestOf = (root: string) => createHash("sha256").update(root).digest("hex");
type Harness = Awaited<ReturnType<typeof startOpenCode>>;

/** The mark that a deletion leaves in the capture queue of each project, as the store tells it; it holds no text. */
const MARK =
    "message_id = '' AND text = '' AND abandoned_at_ms IS NOT NULL AND last_error = 'dropped_by_user'";

/** How many rows of the daemon's memory store are the session's, over every table that names sessions, its deletion's
 * marks apart. */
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
                        `SELECT COUNT(*) AS rows FROM "${name}" WHERE session_id = ?${name === "memory_capture_jobs" ? ` AND NOT (${MARK})` : ""}`,
                    )
                    .get(sessionId),
            )
            .reduce((sum, row) => sum + (row?.rows ?? 0), 0);
    } finally {
        db.close();
    }
}

/** What the daemon keeps of the session: rows of its history, and live captures of its messages in any project. */
async function kept(h: Harness, sessionId: string) {
    await h.host.settledSourceCapture();
    const captures = (await h.host.liveSourceDescriptors()).filter(({ identity }) =>
        Object.values(identity).includes(sessionId),
    );
    const projects = [...new Set(captures.map(({ identity }) => String(identity.project_id)))];
    return { rows: storedRows(h, sessionId), captures: captures.length, projects };
}

async function deletedWhole(
    how: "not resumed" | "resumed" | "worktree removed" | "repository removed",
): Promise<void> {
    const h = await startOpenCode(true);
    try {
        const folder = join(h.env.workdir, "docs", "plans");
        mkdirSync(folder, { recursive: true });
        const worktree = join(h.env.workdir, "docs");
        const isWorktree = how === "worktree removed";
        if (isWorktree) writeFileSync(join(worktree, ".git"), "gitdir: elsewhere");
        const isRepository = how === "repository removed";
        if (isRepository) mkdirSync(join(worktree, ".git"));
        const sessionId = await h.createSession(folder);
        await h.sendPrompt(sessionId, "Name every temporary file with the prefix zq17.");
        const before = await kept(h, sessionId);
        expect(before.rows).toBeGreaterThan(0);
        expect(before.projects).toHaveLength(1);
        // The root that no folder shows at the deletion.
        if (isRepository) expect(before.projects).toEqual([digestOf(realpathSync(worktree))]);

        if (isWorktree) rmSync(worktree, { recursive: true });
        else if (isRepository) rmdirSync(join(worktree, ".git"));
        else mkdirSync(join(h.env.workdir, ".git"));
        await h.restart();
        if (how === "resumed") {
            await h.sendPrompt(sessionId, "Go on under the checkout's root.");
            const { projects } = await kept(h, sessionId);
            expect(projects).toHaveLength(2);
            expect(projects).toContain(before.projects[0] ?? "");
        }
        const session = h.client.session as unknown as {
            delete(request: { path: { id: string } }): Promise<{ error?: unknown }>;
        };
        const { error } = await session.delete({ path: { id: sessionId } });
        expect(error).toBeUndefined();
        if (isWorktree) await h.sendPrompt(await h.createSession(), "Begin another session.");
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

describe.skipIf(!prereqs.ok)(
    "an OpenCode session whose root is another one at its deletion",
    () => {
        it("leaves no stored history and no captured message once it is deleted", async () => {
            await deletedWhole("not resumed");
        }, 600_000);

        it("leaves none either where it went on under the checkout's root", async () => {
            await deletedWhole("resumed");
        }, 600_000);

        it("leaves none of a session below a worktree that was removed since", async () => {
            await deletedWhole("worktree removed");
        }, 600_000);

        it("leaves none of a session in a folder whose repository was taken away since", async () => {
            await deletedWhole("repository removed");
        }, 600_000);
    },
);
