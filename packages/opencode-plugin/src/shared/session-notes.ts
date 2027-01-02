/**
 * The sessions of OpenCode that the daemon can hold, each with a small note beside the store. OpenCode reports a deletion once
 * and leaves no trace of it in its database, so one that it makes while nobody listens is heard of by nobody: Eidnara's entry
 * is out of its settings, her configuration file is refused, or the volume of the store is not mounted. A session is noted
 * here while OpenCode's database holds it, ahead of its calls to the daemon, and one that is noted and that the same database
 * holds no more was deleted. The deletion is then noted as any other (`session-deletions.ts`), and this note goes.
 *
 * What one database, store or person's name has noted says nothing of another's, so each has notes of its own: a session of
 * another database or another machine is not missed here, and a database that cannot be read gives no answer at all.
 */

import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import type { RustModeModuleClient } from "../hooks/context/transform-session-client";
import { writeFileAtomicSync } from "./atomic-file";
import { getEidnaraStorageDir } from "./data-path";
import { log } from "./logger";
import { type HeldSession, readHeldSessions } from "./opencode-sessions";
import { isRecord } from "./record-type-guard";
import { readRegularFileSync } from "./regular-file";

const MAX_NOTE_BYTES = 64 * 1024;

export type NotingClient = Pick<RustModeModuleClient, "store" | "personOf">;

const digest = (words: string): string => createHash("sha256").update(words).digest("hex");
const notesDirectory = () => join(getEidnaraStorageDir(), "sessions");

/** Whose notes they are, by which each name ends. The person is the one whom the next route names. */
const ownerOf = (client: NotingClient, database: string): string =>
    digest(JSON.stringify([database, client.store, client.personOf?.("", "")?.name]));
const nameOf = (sessionId: string, owner: string): string => `${digest(sessionId)}-${owner}`;

/** The names of all notes, and none where nothing was noted. */
function noteNames(): string[] {
    try {
        return readdirSync(notesDirectory());
    } catch (error) {
        if (isRecord(error) && error.code === "ENOENT") return [];
        throw error;
    }
}

/** The note of that name. One that is gone, damaged or cannot be read gives none, and stays. */
function readNote(name: string): HeldSession | undefined {
    try {
        const text = readRegularFileSync(join(notesDirectory(), name), MAX_NOTE_BYTES);
        const { id, directory, changedAt } = JSON.parse(text) as HeldSession;
        const isWhole = typeof directory === "string" && typeof changedAt === "number";
        return isWhole && name.startsWith(digest(id)) ? { id, directory, changedAt } : undefined;
    } catch {
        return undefined;
    }
}

/** Notes the session as OpenCode's database has it, unless the note says so already. */
function write({ id, directory, changedAt }: HeldSession, owner: string): void {
    const name = nameOf(id, owner);
    const noted = readNote(name);
    if (noted?.changedAt === changedAt && noted.directory === directory) return;
    mkdirSync(notesDirectory(), { recursive: true, mode: 0o700 });
    const file = join(notesDirectory(), name);
    writeFileAtomicSync(file, JSON.stringify({ id, directory, changedAt }));
}

/** Notes a session ahead of a call that names it, with the time of its last change by then, unless OpenCode's database does
 * not hold it. */
export function noteSession(client: NotingClient, sessionId: string): void {
    readHeldSessions(({ database, one }) => {
        const session = one(sessionId);
        if (session) write(session, ownerOf(client, database));
    });
}

/** Notes every session that OpenCode's database holds: an earlier release, which noted none, can have stored any of them. */
export function noteHeldSessions(client: NotingClient): void {
    readHeldSessions(({ database, all }) => {
        const owner = ownerOf(client, database);
        for (const session of all()) write(session, owner);
    });
}

/** Takes away the note of a session whose deletion is noted. */
export function forgetSession(client: NotingClient, sessionId: string): void {
    readHeldSessions(({ database }) =>
        rmSync(join(notesDirectory(), nameOf(sessionId, ownerOf(client, database))), {
            force: true,
        }),
    );
}

/**
 * The sessions that were noted and that OpenCode's database holds no more. One of which a message is left there is none of
 * them, since OpenCode deletes both. Where a session that stands was changed last ahead of the time in its note, the
 * database is an older copy of itself, and what it lacks can have begun behind the copy. So nothing counts as deleted then,
 * and the notes of what it lacks go.
 */
export function goneSessions(client: NotingClient): HeldSession[] {
    const gone = readHeldSessions(({ database, all, one, hasMessage }) => {
        const owner = ownerOf(client, database);
        const names = noteNames().filter((name) => name.endsWith(owner));
        const standing = new Set(all().map(({ id }) => nameOf(id, owner)));
        const lacking = names.filter((name) => !standing.has(name));
        // The session is read behind its note: another process can change both in this moment.
        const isOlder = (name: string) => {
            const noted = readNote(name);
            return noted !== undefined && (one(noted.id)?.changedAt ?? Infinity) < noted.changedAt;
        };
        if (lacking.length > 0 && names.some(isOlder)) {
            log.warn(
                "OpenCode's database is an older copy of itself, so no session that it lacks counts as deleted",
            );
            for (const name of lacking) rmSync(join(notesDirectory(), name), { force: true });
            return [];
        }
        return lacking.flatMap((name) => readNote(name) ?? []).filter(({ id }) => !hasMessage(id));
    });
    return gone ?? [];
}
