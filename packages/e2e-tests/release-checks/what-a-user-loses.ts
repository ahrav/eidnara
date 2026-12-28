/**
 * What the daemon does for the users of `src/held-back.ts`, with the packages of one release or of several.
 *
 *     bun release-checks/what-a-user-loses.ts BEFORE... CANDIDATE
 *
 * Each argument is a directory in which `npm install` of the tarballs of one release ran. Each user has a session of
 * OpenCode for each release. The session itself talks to Bedrock, and the summarizer's model is one of OpenAI's, so each
 * call to OpenAI is the daemon's. None arrives: what stands between refuses the host and counts it. So no session has a
 * summary or a memory here, and the count says whether the daemon tried, and whether what was typed was queued.
 *
 * Of the candidate, the last argument, each user has to get what the list says. Of the releases ahead of it nothing is
 * judged, and where a user got more of one of them, that is said. With `ONLY=TEXT` the users run whose name has that text,
 * and `AT_ONCE` says how many sessions run at a time (3). It needs `openssl` on `PATH`. OpenCode, the plugin and the daemon
 * are real, the keys are made up, and no request for a model leaves the machine.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pinnedNodeOnPath } from "../src/bedrock-peer/harness-runtime";
import { CREDENTIALS, isolateProviderEnv, waitFor } from "../src/bedrock-peer/scenario";
import { BedrockPeer } from "../src/bedrock-peer/server";
import { startTlsFront } from "../src/bedrock-peer/tls-front";
import { type Gets, HELD_BACK, type HeldBack, made, SUMMARIZER } from "../src/held-back";
import {
    EIDNARA_CONFIG,
    Ends,
    Install,
    missingPackages,
    openCodeUser,
    Store,
} from "../src/installed-update";
import { numberedAnswer } from "../src/numbered-talk";

/** A start copies the payload before a session has a daemon. */
const START_MS = 240_000;
/** How long the daemon has for a call behind each of the last prompts. */
const CALL_MS = 15_000;
const BALLAST = "ballast words ".repeat(400);
/** What the model says it was sent: little, and enough of the window for a summary. */
const LITTLE = 3_000;
const FULL = 27_000;
const OPENAI = "api.openai.com";

const releases = process.argv.slice(2).map((path) => resolve(path));
const node = pinnedNodeOnPath();
const missing = releases.flatMap((path) => missingPackages(path));
if (releases.length === 0 || missing.length > 0 || !node.ok) {
    console.error(
        `NOT READ: missing ${missing.join(", ") || "an argument"}${node.ok ? "" : `; ${node.reason}`}`,
    );
    process.exit(1);
}
const restore = isolateProviderEnv();

async function walk(release: string, own: HeldBack, ends: Ends): Promise<[Gets, string]> {
    const peer = new BedrockPeer(CREDENTIALS);
    await peer.start();
    ends.add(() => peer.stop());
    peer.says = numberedAnswer;
    peer.conversationInputTokens = LITTLE;
    const install = new Install();
    ends.add(() => install.remove());
    install.replaceWith(release);
    const front = await startTlsFront(peer);
    ends.add(front.stop);
    const env = { ...front.env, OPENAI_API_KEY: made("envkey") };
    const history_summarizer = own.chain ?? { model: SUMMARIZER };
    const config = () => ({ ...EIDNARA_CONFIG, history_summarizer });
    const user = openCodeUser(install, { ...front, env }, config, own.config);
    ends.add(() => user.remove());
    ends.add(() => install.stopDaemon(user.dataDir));
    if (own.stored) {
        const directory = join(user.dataDir, "opencode");
        mkdirSync(directory, { recursive: true });
        writeFileSync(join(directory, "auth.json"), JSON.stringify(own.stored), { mode: 0o600 });
    }
    const terminal = await user.open();
    ends.add(() => terminal.close());
    // Nothing need be queued here, so the daemon shows itself by the answer to a question, which drops nothing.
    await waitFor(
        "a daemon",
        async () => {
            await terminal.prompt("Good morning.");
            await Bun.sleep(2_000);
            const answer = await terminal.command("eidnara-memory-mark", "drop-waiting all");
            return /--yes|Nothing Waits/.test(answer) || undefined;
        },
        START_MS,
        terminal.log,
    );
    for (let turn = 1; turn <= 6; turn += 1) await terminal.prompt(`Filler ${turn}: ${BALLAST}`);
    peer.conversationInputTokens = FULL;
    for (const text of [`Go on: ${BALLAST}`, "Sign each commit.", "And now?"]) {
        await terminal.prompt(text);
        await Bun.sleep(CALL_MS);
    }
    const calls = front.refused.filter((host) => host === OPENAI).length;
    const { queued } = new Store(user.dataDir).queue(terminal.sessionId);
    const gets =
        calls > 0 ? (queued > 0 ? "both" : "summaries") : queued > 0 ? "memory" : "nothing";
    const seen =
        `    calls of the daemon to OpenAI: ${calls}; messages queued for memory: ${queued}` +
        `\n    what OpenCode was told: ${JSON.stringify(terminal.told)}`;
    return [gets, seen];
}

const has = (gets: Gets | undefined, what: "summaries" | "memory") =>
    gets === "both" || gets === what;
/** What `before` has and `after` has not. */
const lost = (before: Gets | undefined, after: Gets): string[] =>
    (["summaries", "memory"] as const).filter((what) => has(before, what) && !has(after, what));

const only = process.env.ONLY ?? "";
const waiting = Object.entries(HELD_BACK).filter(([name]) => name.includes(only));
let isAsListed = waiting.length > 0;

async function user([name, own]: [string, HeldBack]): Promise<void> {
    const lines = [name];
    const got: Gets[] = [];
    for (const release of releases) {
        const ends = new Ends();
        try {
            const [gets, seen] = await walk(release, own, ends);
            got.push(gets);
            lines.push(`  ${release}: ${gets}`, seen);
        } catch (error) {
            isAsListed = false;
            lines.push(`  ${release}: NOT READ: ${error}`);
        } finally {
            await ends.run();
        }
    }
    const last = got.at(-1);
    if (last !== undefined && got.length === releases.length) {
        const gone = [...new Set(got.slice(0, -1).flatMap((gets) => lost(gets, last)))];
        if (gone.length > 0)
            lines.push(
                `  LOST SINCE THE RELEASE BEFORE: ${gone.join(" and ")}` +
                    `${own.chosen === undefined ? ", AND NOBODY CHOSE THAT" : `, chosen, since ${own.chosen}`}`,
            );
        const isRight = last === own.gets;
        isAsListed &&= isRight;
        lines.push(isRight ? "  as listed" : `  NOT AS LISTED: ${own.gets}`);
    }
    console.log(lines.join("\n"));
}

const lane = async (): Promise<void> => {
    for (let next = waiting.shift(); next; next = waiting.shift()) await user(next);
};
await Promise.all(Array.from({ length: Number(process.env.AT_ONCE ?? 3) }, lane));
restore();
process.exit(isAsListed ? 0 : 1);
