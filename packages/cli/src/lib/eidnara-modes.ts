import { type ConfigAdmission, loadUserTierConfigDetailed } from "@eidnara/opencode/config";
import { isCompactionEnabled } from "@eidnara/opencode/config/agent-disable";
import { MAX_CONFIG_TIER_BYTES } from "@eidnara/opencode/config/config-paths";
import { checkNesting, isMissingTier } from "@eidnara/opencode/config/fold-authority";
import { memorySwitchIn } from "@eidnara/opencode/config/project-security";
import { parseConfigJsonc } from "@eidnara/opencode/shared/jsonc-parser";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { printableLine } from "./terminal-text";

/** A line of its own behind the warning of both setups, and the line of OpenCode's doctor, that Eidnara is disabled. */
export const DISABLED_KEEPS_OUT =
    'What you type while it is disabled is not read into memory when you turn it on again by changing your user file; a removed file does not tell that Eidnara was off. What was stored before stays and is served again then. The README\'s "Turning Eidnara off" says when something typed can still be read.';

export interface EidnaraModes {
    enabled: boolean;
    compactionEnabled: boolean;
    memoryEnabled: boolean;
    admission: ConfigAdmission;
}

/**
 * Reads the shared user config only: setup edits global host settings, so a project-tier opt-out must not switch a native manager back on for every other project.
 * `planned.summarizerModel` supplies the `history_summarizer.model` setup writes, and setup deletes `disable` with it, so the compaction mode reflects the post-setup config.
 */
export function readEidnaraModes(
    configPath: string | undefined,
    planned: { summarizerModel?: string } = {},
): EidnaraModes {
    const { config, admission } = loadUserTierConfigDetailed(configPath);
    const enabled = config.enabled !== false;
    const history_summarizer =
        planned.summarizerModel === undefined
            ? config.history_summarizer
            : {
                  ...config.history_summarizer,
                  model: planned.summarizerModel,
                  disable: undefined,
              };
    return {
        enabled,
        compactionEnabled: compactionEnabledFor({ ...config, history_summarizer }),
        memoryEnabled: enabled && config.memory.enabled !== false,
        admission,
    };
}

export type ProjectModeReport =
    | { kind: "memory-opt-out" }
    | { kind: "none" }
    | { kind: "unreadable" };

/** Host native settings are global, so setup uses the shared modes and reports a project memory opt-out. */
export function projectModeOverrides(
    projectConfigPath: string,
    shared: EidnaraModes,
): ProjectModeReport {
    let project: unknown;
    try {
        const text = readRegularFileSync(projectConfigPath, MAX_CONFIG_TIER_BYTES);
        checkNesting(text);
        project = parseConfigJsonc(text);
    } catch (error) {
        return isMissingTier(error, projectConfigPath) ? { kind: "none" } : { kind: "unreadable" };
    }
    if (!isRecord(project)) return { kind: "unreadable" };
    // `project-security.ts` discards a project-tier `enabled` and the `enabled` leaf of its `compaction` block, each with a warning.
    // `constrainProjectMemorySwitches` in `project-security.ts` drops a project `memory.enabled: true` over a user `false`, so only a project's no over a shared `true` changes the memory mode.
    const memory = memorySwitchIn(project, "enabled") ?? true;
    return memory !== true && shared.memoryEnabled ? { kind: "memory-opt-out" } : { kind: "none" };
}

const PROJECT_PATH_MAX_LENGTH = 300;

/** `printableLine` keeps a repository-controlled project path on one bounded warning line. */
export function displayedProjectPath(path: string): string {
    return printableLine(path, PROJECT_PATH_MAX_LENGTH);
}

export function unreadableProjectConfigWarning(projectConfigPath: string): string {
    return `Project config ${displayedProjectPath(projectConfigPath)} could not be read as a JSONC object, so setup did not compare its mode settings with the shared config.`;
}

export function projectModeWarning(
    projectConfigPath: string,
    shared: EidnaraModes,
    optOutEffect: string,
): string | undefined {
    const report = projectModeOverrides(projectConfigPath, shared);
    if (report.kind === "unreadable") return unreadableProjectConfigWarning(projectConfigPath);
    if (report.kind === "none") return undefined;
    return `Project config ${displayedProjectPath(projectConfigPath)} overrides memory.enabled: false; ${optOutEffect}`;
}

/** With `enabled: false` Eidnara compaction counts as off whatever the compaction setting says, and callers leave each native manager as found. */
export function compactionEnabledFor(config: {
    enabled?: unknown;
    compaction?: unknown;
    history_summarizer?: unknown;
}): boolean {
    if (config.enabled === false) return false;
    return isCompactionEnabled({
        compaction: isRecord(config.compaction) ? config.compaction : null,
        history_summarizer: config.history_summarizer,
    });
}
