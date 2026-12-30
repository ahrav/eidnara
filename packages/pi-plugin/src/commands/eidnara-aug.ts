/**
 *
 * packages/plugin/src/hooks/context/command-handler.ts#executeAugmentation):
 * The command sends the preparing notification without including it in the LLM prompt.
 *      `<context_researcher-augmentation>` block.
 * The augmented user message starts the next turn.
 *
 * `pi.sendUserMessage(content)` queues the augmented prompt for the next turn.
 * `pi.sendUserMessage(content)` queues the augmented prompt as the next turn.
 * If the context_researcher subprocess fails, Pi sends the original prompt unaugmented.
 *
 * The augmentation is sent as a new user message rather than mutating a cached prefix.
 * Each `<context_researcher-augmentation>` invocation creates a one-shot user turn.
 * The augmentation does not persist as a prefix change.
 */

import type { ExtensionAPI, ExtensionCommandContext } from "@earendil-works/pi-coding-agent";
import { isKeyRelease, isKeyRepeat, matchesKey } from "@earendil-works/pi-tui";
import { withContentLanguageDirective } from "@eidnara/opencode/agents/language-directive";
import {
    CONTEXT_RESEARCHER_SYSTEM_PROMPT,
    isEmptyContextResearcherResult,
    stripThinkingBlocks,
} from "@eidnara/opencode/features/context/context-researcher/core";
import { resolveProjectIdentityForSession } from "@eidnara/opencode/features/context/project-identity";
import { log, sessionLog } from "@eidnara/opencode/shared/logger";

import { PiSubagentRunner } from "../subagent-runner";

/**
 *
 */
export interface PiContextResearcherConfig {
    /** The `model` value must use `provider/model` form, such as `anthropic/claude-haiku-4-5`. */
    model: string;
    /* */
    systemPrompt?: string;
    /* */
    timeoutMs?: number;
    /** `thinking_level` sets Pi's `--thinking <level>` value for the context_researcher subagent. */
    thinking_level?: string;
    /** `fallbackModels` are tried after the primary context_researcher model. */
    fallbackModels?: readonly string[];
    language?: string;
    /** User-level configuration can allow sessions started exactly in the canonical home directory. */
    allowHomeProject?: boolean;
}

const NEEDS_INTERFACE =
    "/eidnara-aug needs a session with an interface. Your prompt was not sent.\n";

type ResolveContextResearcherConfig = (ctx: {
    cwd: string;
}) => PiContextResearcherConfig | undefined;

/**
 * `offText` says why there is no `config`.
 *
 * `sent` learns each text the command sends, and the prompt the command was given for it and when,
 * before Pi's `input` event carries the text with the source `extension`: the prompt alone counts as
 * typed, where its session has an interface. Pi names no source to a command's handler, so this
 * includes a prompt another extension dispatched with `expandPromptTemplates: true`.
 *
 * `ended` aborts as the session ends. Pi's `ctx` throws once that end is over, so the command reads it no more.
 */
export function registerCtxAugCommand(
    pi: ExtensionAPI,
    config: PiContextResearcherConfig | undefined | ResolveContextResearcherConfig,
    offText: (ctx: { cwd: string }) => string,
    sent?: (
        text: string,
        typed: { prompt: string; at: number },
        ctx: ExtensionCommandContext,
    ) => void,
    ended?: AbortSignal,
): void {
    const runner = new PiSubagentRunner();
    /** Of all the prompts that wait, since the notice of each names the key. */
    let cancel = new AbortController();

    pi.registerCommand("eidnara-aug", {
        description: "Augment your prompt with relevant project context (context_researcher)",
        handler: async (args, ctx) => {
            if (ended?.aborted) return;
            // Pi ends such a session as soon as the command returns, so the turn of a prompt it sent never runs.
            if (!ctx.hasUI) {
                process.stderr.write(NEEDS_INTERFACE);
                process.exitCode = 1;
                return;
            }
            const prompt = args.trim();
            const typed = { prompt, at: Date.now() };
            const send = (text: string): void => {
                sent?.(text, typed, ctx);
                // The agent can be at work by now, or it was already as the command was typed. Pi refuses a text
                // that does not say where it goes then, and nobody would have the prompt. Enter says the same.
                pi.sendUserMessage(text, { deliverAs: "steer" });
            };

            // The session label uses the branch's last entry ID to correlate logs.
            const branch = ctx.sessionManager.getBranch();
            const lastEntryId = branch.length > 0 ? branch[branch.length - 1]?.id : "unknown";
            const sessionLabel = `pi-session-${lastEntryId}`;
            const currentConfig = typeof config === "function" ? config(ctx) : config;

            if (!currentConfig) {
                ctx.ui.notify(`/eidnara-aug: ${offText(ctx)}`, "warning");
                return;
            }

            if (prompt.length === 0) {
                ctx.ui.notify(
                    "/eidnara-aug: Usage `/eidnara-aug <your prompt>` — provide a prompt to augment with project memory context.",
                    "info",
                );
                return;
            }

            // Pi hands an extension the keys of its own terminal alone, and `hasUI` holds in RPC mode too.
            const hearsKeys = ctx.mode === "tui";
            if (ctx.hasUI) {
                ctx.ui.notify(
                    hearsKeys
                        ? "🔍 Preparing augmentation… Press Escape to cancel. Your prompt is then not sent."
                        : "🔍 Preparing augmentation…",
                    "info",
                );
            }

            sessionLog(sessionLabel, "/eidnara-aug: spawning context_researcher", {
                model: currentConfig.model,
            });

            const projectIdentity = resolveProjectIdentityForSession(
                ctx.cwd,
                currentConfig.allowHomeProject,
            );
            if (!projectIdentity) {
                sessionLog(
                    sessionLabel,
                    "Error: Could not resolve project identity for context_researcher.",
                );
                if (ctx.hasUI) {
                    ctx.ui.notify(
                        "/eidnara-aug: this directory has no project identity (sessions started in the home directory are excluded unless user-level config sets `allow_home_project`). Run from a project directory, or send the prompt without /eidnara-aug.",
                        "warning",
                    );
                    return;
                }
                // Without a UI, `notify` is a no-op, so send the original prompt unless the user
                // aborted; `sendUserMessage` after an abort would start a new turn.
                if (ctx.signal?.aborted) {
                    sessionLog(
                        sessionLabel,
                        "/eidnara-aug: aborted before context_researcher spawn; prompt not sent",
                    );
                    return;
                }
                sessionLog(
                    sessionLabel,
                    "/eidnara-aug: no project identity and no UI; sending prompt without augmentation",
                );
                send(prompt);
                return;
            }
            sessionLog(sessionLabel, "/eidnara-aug: project identity", projectIdentity);

            const stops = [cancel.signal, ended, ctx.signal].filter((stop) => stop !== undefined);
            const signal = AbortSignal.any(stops);
            const unlisten = hearsKeys
                ? ctx.ui.onTerminalInput((data) => {
                      // Some terminals report these too. The press came ahead of this prompt, or has done its work.
                      if (isKeyRelease(data) || isKeyRepeat(data)) return undefined;
                      if (!matchesKey(data, "escape")) return undefined;
                      cancel.abort();
                      cancel = new AbortController();
                      // Where the agent is at work, the same press stops its turn as well.
                      return { consume: ctx.isIdle() };
                  })
                : undefined;
            const run = runner.run({
                agent: "context-researcher",
                systemPrompt: withContentLanguageDirective(
                    currentConfig.systemPrompt ?? CONTEXT_RESEARCHER_SYSTEM_PROMPT,
                    currentConfig.language,
                ),
                userMessage: prompt,
                model: currentConfig.model,
                fallbackModels: currentConfig.fallbackModels,
                timeoutMs: currentConfig.timeoutMs ?? 30_000,
                cwd: ctx.cwd,
                signal,
                thinkingLevel: currentConfig.thinking_level,
                accountingSessionId: sessionLabel,
                accountingSubagent: "context-researcher",
            });
            const result = await run.finally(() => unlisten?.());

            // Asked ahead of the result: a stop that meets the answer keeps the prompt back too.
            if (signal.aborted) {
                sessionLog(
                    sessionLabel,
                    "/eidnara-aug: context_researcher aborted; prompt not sent",
                );
                if (!ended?.aborted && ctx.hasUI) {
                    ctx.ui.notify("/eidnara-aug: cancelled. Prompt not sent.", "info");
                }
                return;
            }

            if (!result.ok) {
                // If the context_researcher subprocess fails, Pi sends the original prompt unaugmented.
                // only).
                log(
                    `[eidnara][pi] /eidnara-aug: context_researcher failed (${result.reason}): ${result.error}`,
                );
                if (ctx.hasUI) {
                    ctx.ui.notify(
                        `/eidnara-aug: context_researcher failed (${result.reason}). Sending prompt without augmentation.`,
                        "warning",
                    );
                }
                send(prompt);
                return;
            }

            const context_researcherText = stripThinkingBlocks(result.assistantText);
            sessionLog(
                sessionLabel,
                `/eidnara-aug: context_researcher returned ${context_researcherText.length} chars in ${result.durationMs}ms`,
            );

            if (isEmptyContextResearcherResult(context_researcherText)) {
                send(prompt);
                return;
            }

            const augmentedPrompt = `${prompt}\n\n<context_researcher-augmentation>\n${context_researcherText}\n</context_researcher-augmentation>`;
            send(augmentedPrompt);
        },
    });
}
