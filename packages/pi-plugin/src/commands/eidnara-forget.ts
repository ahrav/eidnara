import { rmSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import type { ExtensionAPI, ExtensionCommandContext } from "@earendil-works/pi-coding-agent";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import type { HostModuleClient } from "@eidnara/opencode/hooks/context/module-transport";
import { writeFileAtomicSync } from "@eidnara/opencode/shared/atomic-file";
import { sessionLog } from "@eidnara/opencode/shared/logger";
import { shownPersonName } from "@eidnara/opencode/shared/named-person";
import { goneSessions, markFile, noteFile, removeMarks } from "../opened-sessions";
import type { RegisterEidnaraMemoryMarkDeps } from "./eidnara-memory-mark";
import { answerCommand, resolveSessionId } from "./pi-command-utils";

export const FORGET_COMMAND = "eidnara-forget";
const NONE = `Eidnara knows no session of this project whose file is gone. It cannot show one that you deleted before the release that brought this command, nor one that ran with --no-session. It leaves out one whose folder is missing too, as on a disk that is not mounted.`;
const NAMED_DAEMON = `Nothing was deleted: your configuration names a daemon with host.connection_file, and sessions of other data folders, which this command cannot see, can be stored in it.`;
const NAME_UNREAD = `Nothing was deleted: your user file could not be read when Pi started, so Eidnara does not know whose sessions it may show. Correct it and type /reload.`;
const NO_ANSWER = `Eidnara's daemon did not say that it is deleted. Nothing is sent again by itself. Run /${FORGET_COMMAND} again to see whether it can still be shown. One that is not shown can still be stored.`;
const NOT_ASKED = `A file of it is back, or it was noted at another place since you were asked. Nothing of it was deleted.`;

type Deps = Pick<RegisterEidnaraMemoryMarkDeps, "drawsEntries" | "lifetimes" | "projectRoot"> & {
    client: Pick<HostModuleClient, "deleteSession" | "closeSession" | "personOf">;
    /** Whether the user's configuration names the daemon. */
    isNamedDaemon: boolean;
    /** Whether the start of the run could not read the user's file, and so not whether it names a person. */
    isNameUnread: boolean;
};

/**
 * What a deletion leaves where names are in use: the daemon takes the waiting messages of other names only where it can
 * prove the session, and its answer does not say whether it did.
 */
const reach = (name: string | undefined): string =>
    `\n\nThis was done under ${name === undefined ? "no name" : `the name ${shownPersonName({ name })}`}. A message of it that still waits to be read for memory under another name can be left.`;

/** The session that `line` stands for, what a yes takes of it and what it leaves. */
const question = (line: string, sessionId: string, name: string | undefined): string =>
    [
        "Pi has no file any more at:",
        line,
        `The session's id is ${shownFilePath(sessionId)}.`,
        "A file that you moved looks the same, and so does one on a disk that is not mounted now. If it can be either, answer no.",
        "If this session is still open in another Pi, press Esc here and close that one first: it would store the session anew.",
        `A yes deletes what Eidnara's daemon stored of this session: the summaries, the messages and the text that the model was shown. A message that still waits to be read for memory goes with them.${name === undefined ? "" : " One that waits under another name can stay."} It does not come back. What stays: the memories made of what you typed there, the text of the agent's notes, a message or an output of a tool that a memory cites, with source capture on also the records of failed commands, which can quote what a command printed, and your backups.`,
        "Until you have answered yes or no once, what waits of it is not read for memory. With a no it stays, and what waits is read again. Esc changes nothing.",
        "Type yes to delete, or no:",
    ].join("\n");

async function forget(
    client: Deps["client"],
    { ui }: ExtensionCommandContext,
    projectRoot: string,
    current: string,
    signal: AbortSignal,
): Promise<string> {
    const name = client.personOf?.(current, projectRoot)?.name;
    const { gone, elsewhere } = goneSessions(projectRoot, current, name);
    const leftOut =
        elsewhere === 0
            ? ""
            : `\n\nLeft out, since they were used in another project too: ${elsewhere}. What is stored of them stays.`;
    if (gone.length === 0) return NONE + leftOut;
    // The number makes each line another one, and the answer of the list is a line.
    const lines = gone.map((places, at) => {
        const files = new Set(places.map(({ sessionFile }) => shownFilePath(sessionFile)));
        return `${at + 1}. ${[...files].join(" and ")}`;
    });
    const title =
        "Pi has no file of these sessions any more. Which one is to be deleted in Eidnara too?";
    const at =
        lines.length === 1 ? 0 : lines.indexOf((await ui.select(title, lines, { signal })) ?? "");
    const [line, places] = [lines[at], gone[at]];
    const sessionId = places?.[0]?.sessionId;
    const typed =
        line && sessionId && (await ui.input(question(line, sessionId, name), "yes", { signal }));
    const isAsShown = () =>
        !signal.aborted &&
        goneSessions(projectRoot, current, name).gone.some((one) => isDeepStrictEqual(one, places));
    if (sessionId && typed && /^\s*no\s*$/i.test(typed)) {
        if (!isAsShown()) return `Left alone: ${line}\n\n${NOT_ASKED}${leftOut}`;
        writeFileAtomicSync(markFile(sessionId, name, "kept"), "");
        return `Nothing was deleted. What still waits of this session is read for memory again: ${line}${leftOut}`;
    }
    if (!sessionId || !typed || !/^\s*yes\s*$/i.test(typed))
        return `Nothing was deleted. Only a yes, typed at the question, deletes.${leftOut}`;
    let outcome = `Not confirmed: ${line}\n\n${NO_ANSWER}`;
    try {
        await client.deleteSession(sessionId, projectRoot, () => {
            if (isAsShown()) return true;
            outcome = `Left alone: ${line}\n\n${NOT_ASKED}`;
            return false;
        });
        const isNamed = name !== undefined || places.some((place) => place.name !== undefined);
        outcome = `Deleted: ${line}${isNamed ? reach(name) : ""}`;
        if (isAsShown()) {
            // The note under a name keeps the session from other names, so it goes last.
            for (const place of [...places].sort((a, b) => Number(!!a.name) - Number(!!b.name)))
                rmSync(noteFile(place), { force: true });
            removeMarks(sessionId, name);
        }
    } catch (error) {
        sessionLog.warn(sessionId, "its deletion is not confirmed:", error);
    } finally {
        client.closeSession(sessionId);
    }
    return outcome + leftOut;
}

export function registerEidnaraForgetCommand(
    pi: ExtensionAPI,
    { client, isNamedDaemon, isNameUnread, lifetimes, projectRoot, drawsEntries }: Deps,
): void {
    pi.registerCommand(FORGET_COMMAND, {
        description: "Delete what Eidnara stored of a session that you deleted in Pi",
        handler: async (_args, ctx) => {
            const current = resolveSessionId(ctx) ?? "";
            const root = projectRoot(ctx);
            const told = await lifetimes.run(current, async (signal) => {
                if (!current || root === undefined)
                    return "Eidnara has no project for this session. Run the command in the folder of the session that you deleted.";
                if (isNamedDaemon) return NAMED_DAEMON;
                if (isNameUnread) return NAME_UNREAD;
                const answer = await forget(client, ctx, root, current, signal);
                // The session that asked is gone, so there is no transcript to answer into.
                return signal.aborted ? undefined : answer;
            });
            if (told === undefined) return;
            const text = `## Eidnara: Deleted Session\n\n${told}`;
            const answer = { title: `/${FORGET_COMMAND}`, text, level: "info" } as const;
            answerCommand({ pi, drawsEntries }, ctx, answer, "answered");
        },
    });
}
