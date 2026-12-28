import { readdirSync, rmSync } from "node:fs";
import { dirname } from "node:path";
import type { ExtensionAPI, ExtensionCommandContext } from "@earendil-works/pi-coding-agent";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import type { HostModuleClient } from "@eidnara/opencode/hooks/context/module-transport";
import { isHostCallError } from "@eidnara/opencode/shared/host-client/errors";
import { sessionLog } from "@eidnara/opencode/shared/logger";
import {
    fileOf,
    goneSessions,
    isStillGone,
    noteFile,
    type OpenedSession,
} from "../opened-sessions";
import type { RegisterEidnaraMemoryMarkDeps } from "./eidnara-memory-mark";
import { answerCommand, resolveSessionId } from "./pi-command-utils";

export const FORGET_COMMAND = "eidnara-forget";
const NONE = `Eidnara knows no session of this project whose file is gone. It cannot show one that you deleted before the release that brought this command, nor one that ran with --no-session. It leaves out one whose folder is missing too, as on a disk that is not mounted.`;
const OPEN = `"Not confirmed" means that Eidnara's daemon did not say that it is deleted. "Left alone" means that the daemon was not asked: a file is back, the session was noted at another place, or there was no answer for another one. Nothing is sent again by itself. Run /${FORGET_COMMAND} again to see which sessions it can still show. One that it does not show can still be stored.`;

type Deps = Pick<RegisterEidnaraMemoryMarkDeps, "drawsEntries" | "lifetimes" | "projectRoot"> & {
    client: Pick<HostModuleClient, "deleteSession" | "closeSession">;
};

/** What a yes takes, each by its name, and what it leaves. A file that was moved looks the same as one that was deleted. */
function question(chosen: readonly OpenedSession[], projectRoot: string): string {
    const places = chosen.flatMap((session) => session.places);
    const isElsewhere = (root: string) => root !== projectRoot;
    const named = places.map(({ projectRoot: root, sessionFile }) => {
        const where = isElsewhere(root) ? `, in the project ${shownFilePath(root)}` : "";
        return `${shownFilePath(sessionFile)}${where}`;
    });
    const scope = places.some((place) => isElsewhere(place.projectRoot))
        ? "in this project and in each one that is named beside a file"
        : "in this project";
    const folders = new Set(places.map(({ sessionFile }) => dirname(sessionFile)));
    const empty = [...folders].filter((folder) => readdirSync(folder).length === 0);
    return [
        "Pi has no file any more at:",
        ...named,
        ...empty.map(
            (folder) =>
                `The folder ${shownFilePath(folder)} is empty. If it is on a disk that is not mounted now, answer no.`,
        ),
        `The daemon that Pi is connected to now deletes what it stored of ${chosen.length === 1 ? "this session" : `these ${chosen.length} sessions`} ${scope}: the summaries, the messages and the text that the model was shown. It does not come back. What stays: the memories made of what you typed there, the text of the agent's notes, what the capture of sources or a memory review keeps of messages and of the output of tools as history, and your backups. If you moved a file and still use its session, answer no.`,
        "Type yes to delete:",
    ].join("\n");
}

async function forget(
    client: Deps["client"],
    { hasUI, ui }: ExtensionCommandContext,
    projectRoot: string,
    current: string,
    signal: AbortSignal,
): Promise<string> {
    const gone = goneSessions(projectRoot, current);
    if (gone.length === 0) return NONE;
    if (!hasUI)
        return `Nothing was deleted: run /${FORGET_COMMAND} in Pi's terminal, which asks for your yes.`;
    const lines = gone.map((session) => shownFilePath(fileOf(session)));
    const title =
        "Pi has no file of these sessions any more. Which are to be deleted in Eidnara too?";
    const all = `All ${gone.length} of them`;
    const line = gone.length === 1 ? lines[0] : await ui.select(title, [...lines, all], { signal });
    const chosen = line === all ? gone : gone.filter((_, at) => lines[at] === line);
    const typed =
        chosen.length > 0 && (await ui.input(question(chosen, projectRoot), "yes", { signal }));
    if (!typed || !/^\s*yes\s*$/i.test(typed)) return "Nothing was deleted.";
    const told: string[] = [];
    let answers = true;
    for (const session of chosen) {
        const { sessionId, places } = session;
        let outcome = "left alone";
        if (answers && !signal.aborted && isStillGone(session)) {
            outcome = "not confirmed";
            try {
                // The daemon refuses a project that it does not know the session by, until the others are gone.
                const roots = [...new Set(places.map(({ projectRoot: root }) => root))];
                const asked = roots.map((root) => client.deleteSession(sessionId, root));
                const failed = (await Promise.allSettled(asked)).find((one) => "reason" in one);
                if (failed) throw failed.reason;
                outcome = "deleted";
                rmSync(noteFile(sessionId), { force: true });
            } catch (error) {
                sessionLog.warn(sessionId, "its deletion is not confirmed:", error);
                answers = isHostCallError(error) && error.kind === "terminal";
            } finally {
                client.closeSession(sessionId);
            }
        }
        told.push(`- ${outcome}: ${shownFilePath(fileOf(session))}`);
    }
    if (!told.every((line) => line.startsWith("- deleted"))) told.push("", OPEN);
    return told.join("\n");
}

export function registerEidnaraForgetCommand(
    pi: ExtensionAPI,
    { client, lifetimes, projectRoot, drawsEntries }: Deps,
): void {
    pi.registerCommand(FORGET_COMMAND, {
        description: "Delete what Eidnara stored of sessions that you deleted in Pi",
        handler: async (_args, ctx) => {
            const current = resolveSessionId(ctx) ?? "";
            const root = projectRoot(ctx);
            const told = await lifetimes.run(current, async (signal) => {
                if (!current || root === undefined)
                    return "Eidnara has no project for this session. Run the command in the folder of the sessions that you deleted.";
                const answer = await forget(client, ctx, root, current, signal);
                // The session that asked is gone, so there is no transcript to answer into.
                return signal.aborted ? undefined : answer;
            });
            if (told === undefined) return;
            const text = `## Eidnara: Deleted Sessions\n\n${told}`;
            const answer = { title: `/${FORGET_COMMAND}`, text, level: "info" } as const;
            answerCommand({ pi, drawsEntries }, ctx, answer, "answered");
        },
    });
}
