import type { ExtensionAPI, ExtensionCommandContext } from "@earendil-works/pi-coding-agent";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import {
    isStatusNotUp,
    NOT_UP_STATUS,
    statusTimeoutMs,
} from "@eidnara/opencode/hooks/context/not-up";
import type { RustSessionStatus } from "@eidnara/opencode/plugin/rpc-handlers";
import { userFileMark } from "@eidnara/opencode/shared/asked-models";
import { newNameLine } from "@eidnara/opencode/shared/changed-name";
import { clip, describeError, getErrorMessage } from "@eidnara/opencode/shared/error-message";
import { editsAloneText } from "@eidnara/opencode/shared/fold-authority-status";
import { errorFields } from "@eidnara/opencode/shared/log-facts";
import { logFact, sessionLog } from "@eidnara/opencode/shared/logger";
import {
    captureStatusText,
    memoryOffBeside,
    memoryStatusText,
} from "@eidnara/opencode/shared/memory-capture";
import { statusProjectLines } from "@eidnara/opencode/shared/memory-project";
import { modelUsageLines } from "@eidnara/opencode/shared/model-usage";
import { personLine } from "@eidnara/opencode/shared/named-person";
import { switchedOff } from "@eidnara/opencode/shared/switched-off";
import {
    formatTailHygiene,
    resolveTailHygieneStatus,
} from "@eidnara/opencode/shared/tail-hygiene-status";
import {
    formatWindowDerivationLine,
    noWindowLine,
    windowUnderFloor,
} from "@eidnara/opencode/shared/window-geometry";
import {
    inactiveToolsLine,
    memoryCountText,
    readStatusMemory,
    type StatusDialogDeps,
    showStatusDialog,
} from "../dialogs/status-dialog";
import { resolvePiWindowGeometry } from "../pi-context-limit";
import {
    callDaemonSession,
    type DaemonSessionDeps,
    formatRustStatusText,
    statusContextLimitTokens,
    statusInputTokens,
} from "./daemon-session-routes";
import {
    answerCommand,
    type CtxStatusLevel,
    resolveSessionId,
    sendCtxStatusMessage,
} from "./pi-command-utils";

export type StatusProjectSettings = Omit<
    StatusDialogDeps,
    "kernelClient" | "unservedAddresses" | "isNamedDaemon" | "foldsNothing" | "person"
>;

export type RegisterCtxStatusDeps = DaemonSessionDeps &
    Pick<StatusDialogDeps, "kernelClient"> & {
        /**
         * Resolves the invoking context's project settings; the daemon request and the dialog then describe the same project.
         * A text is why Eidnara is off in that project, and the whole answer.
         */
        resolveProjectSettings: (ctx: { cwd: string }) => StatusProjectSettings | string;
    };

export function registerCtxStatusCommand(pi: ExtensionAPI, deps: RegisterCtxStatusDeps): void {
    const answer = (
        ctx: ExtensionCommandContext,
        text: string,
        level: CtxStatusLevel,
        details?: unknown,
        /** What the session and the log keep in place of a text that names the session's file. */
        stored = text,
        /** What the log keeps in place of `stored`, which names the person. */
        logged = stored,
    ): void => {
        const content = { title: "/eidnara-status", text, level };
        // The clients of RPC draw no entry of a plugin, and each shows a notification.
        if (ctx.mode === "tui" || ctx.mode === "rpc")
            answerCommand({ pi, drawsEntries: true }, ctx, { ...content, stored }, logged, details);
        else sendCtxStatusMessage(pi, { ...content, text: stored }, details, logged);
    };
    pi.registerCommand("eidnara-status", {
        description: "Show Eidnara status for the current Pi session",
        handler: async (_args, ctx) => {
            const sessionId = resolveSessionId(ctx);
            if (!sessionId) {
                answer(ctx, "## Eidnara Status\n\nNo active Pi session is available.", "error");
                return;
            }
            const settings = deps.resolveProjectSettings(ctx);
            if (typeof settings === "string") {
                answer(ctx, `## Eidnara Status\n\n${settings}`, "error");
                return;
            }
            const dialogDeps: StatusDialogDeps = {
                kernelClient: deps.kernelClient,
                unservedAddresses: deps.unservedAddresses,
                isNamedDaemon: deps.isNamedDaemon,
                foldsNothing: deps.foldsNothing,
                person: (root) => deps.moduleClient.personOf?.(sessionId, root),
                ...settings,
                // A root that is refused by the time of a refresh leaves the dialog as it stands: a refresh that fails keeps its detail.
                projectSettings: () => {
                    const now = deps.resolveProjectSettings(ctx);
                    if (typeof now === "string") throw new Error(now);
                    return now;
                },
            };
            const root = resolveProjectRootDirectory(ctx.cwd);

            const readDaemonStatus = async (looks: boolean) =>
                (await callDaemonSession(
                    deps,
                    ctx,
                    "session.status",
                    {
                        method: "session.status",
                        session_id: sessionId,
                        ...(looks ? { looks } : {}),
                    },
                    // The bound is of the command's own call. The open dialog asks a daemon that has answered.
                    looks ? statusTimeoutMs(deps.moduleClient, sessionId) : undefined,
                )) as RustSessionStatus;

            const mark = userFileMark();
            let daemonStatus: RustSessionStatus | null = null;
            let statusError: string | undefined;
            try {
                daemonStatus = await readDaemonStatus(true);
            } catch (error) {
                statusError = clip(getErrorMessage(error), 500);
                sessionLog(sessionId, `rust session.status failed: ${statusError}`);
                logFact("error", errorFields(error), sessionId);
                if (isStatusNotUp(deps.moduleClient, sessionId, error)) {
                    const { stored } = switchedOff(dialogDeps.projectSwitchesOff);
                    answer(ctx, `${NOT_UP_STATUS} ${stored}`.trimEnd(), "info");
                    return;
                }
            }

            const connection = deps.moduleClient.generation?.();
            let queue = daemonStatus ? await deps.moduleClient.captureQueue?.() : undefined;
            try {
                // The dialog renders a missing daemon answer as zero counts and cannot render
                // compaction-off status, so both cases use the text path, as does a terminal with too few rows for it.
                // Pi draws no dialog over RPC.
                if (ctx.hasUI && ctx.mode !== "rpc" && daemonStatus && !deps.compactionOff) {
                    // The daemon looks at the user's file as the dialog opens, and not each second that it is open. What that
                    // look found stands until a later answer says another word, or until another connection takes the place of
                    // that one, whose daemon has not looked. No other word is kept: an answer without a look says it as long
                    // as it holds. Nor does it stand once the user's file was edited.
                    const { capture } = daemonStatus;
                    let found = capture === "on" || capture === "unanswered" ? { capture } : {};
                    const opened = { ...dialogDeps, queue: () => queue };
                    const isShown = await showStatusDialog(pi, ctx, opened, {
                        initial: daemonStatus,
                        read: async () => {
                            // A queue belongs to the answer that it was read behind, so behind a failed read none stands.
                            queue = undefined;
                            const answer = await readDaemonStatus(false);
                            const isAnother = deps.moduleClient.generation?.() !== connection;
                            const isEdited = userFileMark() !== mark;
                            if (isAnother || isEdited || answer.capture !== undefined) found = {};
                            queue = await deps.moduleClient.captureQueue?.();
                            return { ...found, ...answer };
                        },
                    });
                    if (isShown) return;
                }

                const usage = ctx.getContextUsage?.();
                const windowGeometry = resolvePiWindowGeometry({
                    rawContextWindow: usage?.contextWindow ?? ctx.model?.contextWindow,
                    model: ctx.model,
                });
                const tailHygiene = resolveTailHygieneStatus(daemonStatus?.tail_hygiene);
                const lines = ["## Eidnara Status"];
                if (deps.compactionOff) {
                    lines.push(
                        "",
                        editsAloneText(deps.foldAuthority, "Pi", daemonStatus?.summary) ??
                            `**Compaction:** disabled (${deps.compactionOff}). Pi's own compaction, if it is on, owns the context window.`,
                    );
                }
                if (daemonStatus) {
                    const value = daemonStatus as Record<string, unknown>;
                    const unserved = deps.unservedAddresses?.();
                    lines.push("", formatRustStatusText(value, unserved, deps.isNamedDaemon));
                    // A daemon limit that differs from `usableSoft` would put two denominators on one status, so the derivation renders only when the daemon limit is absent or agrees.
                    const daemonLimit = statusContextLimitTokens(value);
                    // A pass goes by what the model states, also where a virtual model's last answer had a larger window.
                    const statedWindow = windowUnderFloor(ctx.model?.contextWindow);
                    if (statedWindow !== undefined) lines.push(`- ${noWindowLine(statedWindow)}`);
                    else if (
                        windowGeometry &&
                        (daemonLimit ?? windowGeometry.usableSoft) === windowGeometry.usableSoft
                    ) {
                        lines.push(
                            `- ${formatWindowDerivationLine(statusInputTokens(value), windowGeometry)}`,
                        );
                    }
                } else {
                    lines.push(
                        "",
                        `Session status is unavailable: ${statusError ?? "no response"}`,
                    );
                }
                if (tailHygiene !== undefined) {
                    lines.push(
                        "",
                        "### Tail Hygiene",
                        `- Reclaimable / eligible: ${formatTailHygiene(tailHygiene)}`,
                        "- Reasoning is excluded from both terms.",
                    );
                }
                const person = dialogDeps.person?.(root);
                const name = `\n${personLine(person)}`;
                const changed = newNameLine(person, ctx.mode);
                lines.push(name + changed);
                // The root of before the daemon was asked: a lookup of its own could find another by now.
                if (dialogDeps.projectIdentity) {
                    const [heading = "", own = "", ...notes] = statusProjectLines(
                        root,
                        root,
                        ctx.cwd,
                    );
                    lines.push("", heading, own);
                    if (daemonStatus) {
                        const held = await readStatusMemory(
                            dialogDeps,
                            sessionId,
                            root,
                            ctx.signal,
                        );
                        lines.push(`- Memories: ${memoryCountText(held, dialogDeps)}`);
                    }
                    lines.push(...notes);
                }
                const projectOff = dialogDeps.storedProjectCaptureOff;
                const off = switchedOff(dialogDeps.projectSwitchesOff, daemonStatus?.summary);
                if (off.text) lines.push("", off.text);
                const memory = [
                    memoryOffBeside(daemonStatus, dialogDeps.storedMemoryOff, projectOff),
                    dialogDeps.standingNotice,
                    captureStatusText(
                        daemonStatus,
                        dialogDeps.offersCapture === true,
                        !person && !changed,
                    ),
                    memoryStatusText(
                        daemonStatus,
                        dialogDeps.memoryNotice,
                        projectOff,
                        undefined,
                        Boolean(deps.compactionOff) || deps.foldsNothing?.(),
                        dialogDeps.offersCapture === false ? undefined : queue,
                    ),
                ].filter((text) => text !== undefined);
                if (memory.length > 0) lines.push("", `**Memory:** ${memory.join(" ")}`);
                const spent = modelUsageLines(daemonStatus, true);
                if (spent.length > 0) lines.push("", ...spent);
                const isOff = Boolean(deps.compactionOff) && !deps.foldAuthority?.editsAlone;
                const file = ctx.sessionManager.getSessionFile?.();
                const inactive = inactiveToolsLine(pi, isOff, file);
                if (inactive !== undefined) lines.push("", inactive);
                if (dialogDeps.unreadFileNotice) lines.push("", dialogDeps.unreadFileNotice);
                const text = lines.join("\n");
                // Nor does the session keep what the user's file names now.
                const stored = text
                    .replace(changed, "")
                    .replace(off.text, () => off.stored)
                    .replace(inactive ?? "", inactiveToolsLine(pi, isOff) ?? "");
                // The log keeps neither the file nor the name, whose line was joined behind a line break.
                const logged = stored.replace(`\n${name}`, "");
                answer(ctx, text, "info", { sessionId, daemonStatus }, stored, logged);
            } catch (error) {
                answer(ctx, `## Eidnara Status: Failed\n\n${describeError(error).brief}`, "error");
            }
        },
    });
}
