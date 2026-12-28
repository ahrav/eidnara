/**
 * What becomes of the last message where the harness ends while the daemon's store is busy. The user sends a message and
 * ends the harness right behind it. Another connection holds the store's write lock from ahead of the message until a
 * while behind the end, as a long write of the daemon's own does. Each case counts the messages that the queue has once
 * the lock is free: a message that is not there is read for memory only if the same session is opened within 48 hours.
 *
 * `EIDNARA_E2E_UPDATE_TO` names the install of the release, the directory in which `npm install` of its tarballs ran.
 * `EIDNARA_E2E_LAST_MESSAGES` is how many messages each case sends, three where it is not set.
 */
import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { existsSync } from "node:fs";
import { join } from "node:path";
import {
    ensurePiInstall,
    piClosureEntrypoint,
    pinnedNodeOnPath,
    pinnedOpencodeOnPath,
} from "../src/bedrock-peer/harness-runtime";
import { CREDENTIALS, isolateProviderEnv, waitFor } from "../src/bedrock-peer/scenario";
import { BedrockPeer } from "../src/bedrock-peer/server";
import { startTlsFront } from "../src/bedrock-peer/tls-front";
import {
    Ends,
    Install,
    missingPackages,
    openCodeUser,
    piUser,
    type Terminal,
    type User,
} from "../src/installed-update";
import { detectPiPrereqs } from "../src/pi-runner/spawn";

const RELEASE = process.env.EIDNARA_E2E_UPDATE_TO ?? "";
const active = RELEASE !== "";
const MESSAGES = Number(process.env.EIDNARA_E2E_LAST_MESSAGES ?? 3);

const WALK_MS = 2_400_000;
/** A start copies the payload before a session has a daemon. */
const START_MS = 240_000;
/** How long a write that goes on behind the harness may take, once the lock is free. */
const LATE_WRITE_MS = 8_000;

/** How long the lock is held behind the end. SQLite's own wait ends after five seconds, and the message comes ahead of the end. */
const HELD_MS = [undefined, 500, 1_500, 3_500] as const;
/** How long behind the message the harness ends. */
const ENDS_AFTER_MS = [200, 1_000] as const;
const WAYS = ["quit", "killed"] as const;

type Harness = "Pi" | "OpenCode";
interface Case {
    readonly way: (typeof WAYS)[number];
    readonly endsAfterMs: number;
    readonly heldMs: number | undefined;
    kept: number;
    lost: number;
    /** How long each end took. */
    readonly endMs: number[];
}

const storeOf = (dataDir: string) => join(dataDir, "eidnara", "context", "store.db");

/** How many messages of the user the queue has had of a session, read or not. */
function handedIn(dataDir: string, sessionId: string): number {
    if (!existsSync(storeOf(dataDir))) return 0;
    const db = new Database(storeOf(dataDir), { readonly: true });
    try {
        db.run("PRAGMA busy_timeout = 5000");
        const row = db
            .query<{ count: number }, [string]>(
                "SELECT count(*) AS count FROM memory_capture_jobs WHERE session_id = ? AND role = 'user'",
            )
            .get(sessionId);
        return row?.count ?? 0;
    } finally {
        db.close();
    }
}

/** Takes the store's write lock, and answers with what gives it back. */
function holdStore(dataDir: string): () => void {
    const db = new Database(storeOf(dataDir), { readwrite: true, create: false });
    db.run("PRAGMA busy_timeout = 5000");
    db.run("BEGIN IMMEDIATE");
    return () => {
        db.run("ROLLBACK");
        db.close();
    };
}

async function count(harness: Harness, ends: Ends): Promise<Case[]> {
    const peer = new BedrockPeer(CREDENTIALS);
    await peer.start();
    ends.add(() => peer.stop());
    const install = new Install();
    ends.add(() => install.remove());
    install.replaceWith(RELEASE);
    let user: User;
    if (harness === "Pi") {
        const pinned = piClosureEntrypoint(ensurePiInstall());
        user = piUser(install, peer, () => pinned);
    } else {
        const front = await startTlsFront(peer);
        ends.add(front.stop);
        user = openCodeUser(install, front);
    }
    ends.add(() => user.remove());
    ends.add(() => install.stopDaemon(user.dataDir));
    const { dataDir } = user;

    /** Says good morning until the queue has a message of the session, and answers how many it has. */
    const untilOn = (terminal: Terminal): Promise<number> =>
        waitFor(
            `a daemon that takes the messages of ${harness}`,
            async () => {
                await terminal.prompt("Good morning.");
                // An earlier good morning can come in behind the first, so the count has to stand for a second.
                const count = handedIn(dataDir, terminal.sessionId);
                await Bun.sleep(1_000);
                return count > 0 && count === handedIn(dataDir, terminal.sessionId)
                    ? count
                    : undefined;
            },
            START_MS,
            terminal.log,
        );

    const cases: Case[] = WAYS.flatMap((way) =>
        ENDS_AFTER_MS.flatMap((endsAfterMs) =>
            HELD_MS.map((heldMs) => ({ way, endsAfterMs, heldMs, kept: 0, lost: 0, endMs: [] })),
        ),
    );
    for (let round = 1; round <= MESSAGES; round += 1)
        for (const each of cases) {
            const terminal = await user.open();
            ends.add(() => terminal.close());
            const before = await untilOn(terminal);
            const release = each.heldMs === undefined ? undefined : holdStore(dataDir);
            let isFree = Promise.resolve();
            try {
                // The end takes the answer of this one with it.
                void terminal.prompt("Name every temporary file with zq17.").catch(() => undefined);
                await Bun.sleep(each.endsAfterMs);
                isFree = Bun.sleep(each.heldMs ?? 0);
                const from = performance.now();
                if (each.way === "killed") terminal.kill();
                const end = each.way === "killed" ? terminal.close() : terminal.quit();
                await Promise.all([
                    end.then(() => each.endMs.push(Math.round(performance.now() - from))),
                    isFree.then(() => release?.()),
                ]);
            } catch (error) {
                throw new Error(
                    `NOT READ: ${harness}, ${JSON.stringify(each)}\n${terminal.log()}`,
                    {
                        cause: error,
                    },
                );
            }
            const until = Date.now() + LATE_WRITE_MS;
            const isKept = () => handedIn(dataDir, terminal.sessionId) > before;
            while (!isKept() && Date.now() < until) await Bun.sleep(100);
            if (isKept()) each.kept += 1;
            else each.lost += 1;
        }
    const table = cases.map(
        ({ way, endsAfterMs, heldMs, kept, lost, endMs }) =>
            `${way} ${endsAfterMs} ms behind the message, store ${heldMs === undefined ? "free" : `busy ${heldMs} ms longer`}: ` +
            `lost ${lost} of ${kept + lost}, the end took ${endMs.join(", ")} ms`,
    );
    console.log(`[last-message] ${harness} of ${RELEASE}\n${table.join("\n")}`);
    return cases;
}

describe.skipIf(!active)("the last message of a harness that ends while the store is busy", () => {
    const ends = new Ends();
    const seen: Partial<Record<Harness, Case[]>> = {};

    // What fails here was not read, and says nothing of the messages.
    beforeAll(async () => {
        expect(missingPackages(RELEASE)).toEqual([]);
        expect(detectPiPrereqs().skipReason ?? "present").toBe("present");
        for (const pinned of [pinnedOpencodeOnPath(), pinnedNodeOnPath()])
            expect(pinned.ok ? "pinned" : pinned.reason).toBe("pinned");
        ends.add(isolateProviderEnv());
        [seen.Pi, seen.OpenCode] = await Promise.all([count("Pi", ends), count("OpenCode", ends)]);
    }, WALK_MS);

    afterAll(() => ends.run(), START_MS);

    for (const harness of ["Pi", "OpenCode"] as const)
        for (const way of WAYS)
            it(`is in the queue behind ${harness} that is ${way}`, () => {
                const lost = seen[harness]?.filter((each) => each.way === way && each.lost > 0);
                expect(lost).toEqual([]);
            });
});

describe.skipIf(active)("the last message of a harness: skip visibility", () => {
    it("prints why it skips", () => {
        console.log("[last-message] SKIPPED: EIDNARA_E2E_UPDATE_TO names no install");
    });
});
