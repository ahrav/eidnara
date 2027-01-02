/**
 *
 */
import { SUMMARIZER_DISABLED } from "@eidnara/opencode/config/fold-authority";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import { unsupportedMachine } from "@eidnara/opencode/shared/host-lifecycle/bootstrap";
import { SETUP_FOR_OPENCODE } from "@eidnara/opencode/shared/setup-answers";
import type { HarnessAdapter } from "../adapters/types";
import { resolveAdaptersForCommand } from "../lib/harness-select";
import { getSharedUserConfigPath } from "../lib/paths";
import { intro, isPromptCancelledError, log, note, outro, promptIO } from "../lib/prompts";
import { runSetup as runOpenCodeSetup } from "./setup-opencode";
import { runSetup as runPiSetup } from "./setup-pi";

export async function runSetup(argv: string[]): Promise<number> {
    const dryRun = argv.includes("--dry-run");
    intro(dryRun ? "Eidnara setup (dry run)" : "Eidnara setup");

    // A misspelled safety flag such as `--dryrun` must not fall through to real writes.
    const unknown = unknownSetupArguments(argv);
    if (unknown.length > 0) {
        log.error(`Unknown option${unknown.length > 1 ? "s" : ""}: ${unknown.join(", ")}`);
        log.message("Supported options: --dry-run, --harness <opencode|pi>");
        outro("Setup stopped — correct the command arguments and try again.");
        return 1;
    }

    const unsupported = unsupportedMachine();
    if (unsupported !== undefined) {
        log.message(`${unsupported} Nothing was asked, written or registered.`);
        outro("Setup stopped.");
        return 1;
    }

    // Without the flag the selection can ask for a harness. With it, it asks nothing and refuses a bad value first.
    if (!promptIO.interactive && !argv.includes("--harness")) return stopWithoutTerminal();

    let adapters: HarnessAdapter[];
    try {
        adapters = await resolveAdaptersForCommand(argv, {
            allowMulti: false,
            verb: "setup",
        });
    } catch (error) {
        if (isPromptCancelledError(error)) throw error;
        log.error(error instanceof Error ? error.message : String(error));
        outro("Setup stopped — correct the command arguments and try again.");
        return 1;
    }

    if (!promptIO.interactive) return stopWithoutTerminal();

    if (adapters.length === 0) {
        outro("No harness selected. Nothing to do.");
        return 0;
    }

    let anyFailure = false;
    for (const adapter of adapters) {
        log.step(`Configuring ${adapter.displayName} (${adapter.pluginPackageName})…`);

        let code: number;
        try {
            code = await dispatchSetup(adapter, dryRun);
        } catch (error) {
            // The dispatcher maps a cancellation to exit 1; the outro tells the user what happened.
            if (isPromptCancelledError(error)) {
                outro("Setup cancelled — nothing further was changed.");
                throw error;
            }
            log.error(error instanceof Error ? error.message : String(error));
            anyFailure = true;
            continue;
        }
        if (code !== 0) {
            anyFailure = true;
            continue;
        }
        if (!dryRun) printNextSteps(adapter);
    }

    if (anyFailure) {
        outro("Setup finished with warnings — see above.");
        return 1;
    }
    outro(dryRun ? "Dry run done — no changes were made." : "Done.");
    return 0;
}

/**
 * Without a terminal the first question ends as a cancelled one, so setup stops ahead of it. OpenCode reads
 * the file that the message names, whatever harness the run is for, so the message says what OpenCode needs. The stop
 * reads no file, so the message says on conditions what else in that file decides on the summarizer.
 */
function stopWithoutTerminal(): number {
    const path = getSharedUserConfigPath();
    const next =
        path === undefined
            ? "No user configuration directory: set HOME (or XDG_CONFIG_HOME) to an absolute path so eidnara.jsonc has a location."
            : `Run it in a terminal. To set the summarizer model without one, write history_summarizer.model into ${shownFilePath(path)}. Where history_summarizer.module_model names a model there, that one goes ahead, with its own fallbacks: take it out. Where ${SUMMARIZER_DISABLED} in that file, no summarizer model in it is used until you take that key out or set it to false. With memory capture on, messages that waited for a model can go to it as well. Restart OpenCode or Pi after the change. OpenCode reads the same Eidnara config, and where its own compaction is on, Eidnara stays off in OpenCode with a summarizer in that config: for OpenCode, run ${SETUP_FOR_OPENCODE} in a terminal.`;
    log.message(
        `Setup did not run: it asks its questions in a terminal, and standard input is none. Nothing was asked, written or registered. ${next}`,
    );
    outro("Setup stopped.");
    return 1;
}

/**
 * A `--`-prefixed harness value stays unconsumed so the harness parser reports its missing-value error.
 * A second `--harness` is reported as unknown: setup configures one harness, and `parseHarnessFlag` reads only the first.
 */
export function unknownSetupArguments(argv: readonly string[]): string[] {
    const unknown: string[] = [];
    let harnessSeen = false;
    for (let index = 0; index < argv.length; index++) {
        const argument = argv[index];
        if (argument === "--dry-run") continue;
        if (argument === "--harness") {
            const value = argv[index + 1];
            const hasValue = value !== undefined && !value.startsWith("--");
            if (harnessSeen) {
                unknown.push(
                    hasValue ? `${argument} ${value} (repeated)` : `${argument} (repeated)`,
                );
            }
            harnessSeen = true;
            if (hasValue) index++;
            continue;
        }
        unknown.push(argument);
    }
    return unknown;
}

async function dispatchSetup(adapter: HarnessAdapter, dryRun: boolean): Promise<number> {
    switch (adapter.kind) {
        case "opencode":
            return runOpenCodeSetup(dryRun);
        case "pi":
            return runPiSetup({ dryRun });
    }
}

function printNextSteps(adapter: HarnessAdapter): void {
    if (adapter.kind === "opencode") {
        note(
            [
                "Restart OpenCode, including a server that `opencode attach` clients use, so the plugin loads.",
                "Verify with: eidnara doctor",
            ].join("\n"),
            "Next steps",
        );
        return;
    }
    if (adapter.kind === "pi") {
        note(
            [
                "Restart your Pi session so the extension registers.",
                "Verify with: eidnara doctor --harness pi",
            ].join("\n"),
            "Next steps",
        );
    }
}
