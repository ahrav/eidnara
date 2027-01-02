import { dirname, normalize } from "node:path";
import { inspectPluginConfig, loadSessionAdmission, sessionConfigRoot } from "../config";
import {
    COMPACTION_ENABLED_PATH,
    compactionOffCause,
    isCompactionEnabled,
    isEditsAlone,
} from "../config/agent-disable";
import { resolveEidnaraUserConfigPath } from "../config/config-paths";
import {
    describeFoldAuthority,
    type FoldAuthority,
    foldAuthorityOf,
} from "../config/fold-authority";
import { shownFilePath } from "../config/schema/eidnara";
import { followParents } from "../config/variable";
import { physicalIdentityPath } from "../features/context/project-identity";
import { BoundedSessionMap } from "./bounded-session-map";
import {
    type ConflictResult,
    type ConflictWarning,
    detectConflicts,
    formatConflictShort,
    noSummaryNotice,
    type ResolvedCompaction,
    warningTextPrefix,
} from "./conflict-detector";
import { getHarness } from "./harness";
import { markdownCodeSpan } from "./markdown-code-span";

export const RESTART_OTHER_INSTANCES_STEP = "restart other OpenCode instances";
export const DAEMON_RESTART_STEP = "run `eidnara daemon restart`";
export const AUTHORITY_PENDING_WARNING = `authority pending: ${RESTART_OTHER_INSTANCES_STEP}`;
export const ROOT_MISMATCH_WARNING = "configuration root mismatch";
/** Every live fold-authority message begins with one of these, because its first reason is a pending change or a root mismatch. */
export const FOLD_AUTHORITY_WARNING_MARKERS = [
    AUTHORITY_PENDING_WARNING,
    ROOT_MISMATCH_WARNING,
].map(warningTextPrefix);

type AuthorityName = "eidnara" | "native";

export interface DaemonFoldAuthority {
    applied: AuthorityName | "unadopted" | "unknown";
    pending?: { target: AuthorityName; reason: string };
    userConfigPath?: string;
    stalled: boolean;
    /** What the user's file has to do with it, where that is not the lack of a model. */
    stalledBy?: string;
}

export interface PluginFoldAuthority {
    startup: FoldAuthority;
    /** Looks who compacts beside Eidnara. Where anybody does, the loaded configuration has its compaction off from then on. */
    judge: (
        resolvedCompaction?: ResolvedCompaction,
        resolvedPlugins?: readonly unknown[],
    ) => ConflictResult;
    /** Whether OpenCode compacts by itself, by that look. */
    nativeAuto?: boolean;
    /** Whether OpenCode or another plugin in it compacts or prunes, as the routes state it to the daemon. */
    harnessCompacts?: boolean;
    /** What the person is told where that look left the sessions without Eidnara's summaries. */
    conflict?: string;
    /** `isEditsAlone` of the configuration at the startup. */
    editsAlone?: boolean;
    userConfigPath?: string;
    readDisk: () => FoldAuthority;
    /** Receives the session's current warning, or `undefined` when the session has none. */
    publish: (warning: ConflictWarning | undefined, sessionId: string) => void;
}

/** Resolves `true` once the session reflects the warning; `false` or a rejection asks for a retry. */
export type FoldAuthorityDelivery = (
    warning: ConflictWarning | undefined,
    sessionId: string,
) => Promise<boolean>;

export interface FoldAuthorityStatus {
    /** The authority the configuration on disk derives; only the surfaces that print it read the files, and {@link editsAloneText}. */
    disk?: string;
    startup: string;
    applied: DaemonFoldAuthority["applied"];
    pending?: { target: AuthorityName; reason: string; step: string };
    stalled: boolean;
    stalled_by?: string;
    /** {@link editsAloneText}, in the place of the applied authority. */
    edits_alone?: string;
    daemon_user_config?: string;
    plugin_user_config?: string;
    warnings: string[];
    label?: string;
}

export function pluginFoldAuthority(
    directory: string,
    startup: Parameters<typeof foldAuthorityOf>[0] & {
        config: Parameters<typeof isEditsAlone>[0];
    },
    publish: PluginFoldAuthority["publish"],
): PluginFoldAuthority {
    const asked = { ...startup.config };
    // Each copy of the configuration that is made from here on shares this member, and so hears of a later look.
    const compaction = { ...asked.compaction };
    const { enabled } = compaction;
    startup.config.compaction = compaction;
    const authority = foldAuthorityOf(startup);
    return {
        startup: authority,
        judge(resolvedCompaction, resolvedPlugins) {
            const given = {
                compactionEnabled: isCompactionEnabled(asked),
                offCause: compactionOffCause(asked),
                authorityUnknown: startup.admission.status === "unresolved",
                resolvedCompaction,
                resolvedPlugins,
            };
            const found = detectConflicts(directory, given);
            this.nativeAuto = found.nativeCompaction.auto;
            const isOff = found.disposition === "disable";
            // The daemon can read other files than this plugin, and fold where these have Eidnara make no summary.
            this.harnessCompacts =
                authority.kind === "native"
                    ? this.nativeAuto ||
                      detectConflicts(directory, { ...given, compactionEnabled: true })
                          .disposition === "disable"
                    : isOff;
            Object.assign(compaction, { enabled: isOff ? false : enabled });
            this.startup = besideConflict(authority, found);
            this.conflict = isOff ? noSummaryNotice(found) : undefined;
            return found;
        },
        get editsAlone() {
            return isEditsAlone(startup.config);
        },
        userConfigPath: resolveEidnaraUserConfigPath(),
        readDisk: () => {
            try {
                const admission = loadSessionAdmission(directory);
                if (admission.status === "unresolved")
                    return foldAuthorityOf({ config: {}, admission });
                const read = foldAuthorityOf(inspectPluginConfig(sessionConfigRoot(directory)));
                // OpenCode's files say nothing of who compacts in Pi.
                if (getHarness() === "pi") return read;
                const compactionEnabled = read.kind === "eidnara";
                return besideConflict(read, detectConflicts(directory, { compactionEnabled }));
            } catch (error) {
                return {
                    kind: "unresolved",
                    reason: error instanceof Error ? error.message : String(error),
                };
            }
        },
        publish,
    };
}

/** `authority`, or nobody of Eidnara's where `found` ends its folding. */
export const besideConflict = (authority: FoldAuthority, found: ConflictResult): FoldAuthority =>
    found.disposition === "disable"
        ? { kind: "native", reason: found.reasons.join("; "), disabled: true }
        : authority;

/**
 * Delivers a session's state when it differs from the recorded one, including an `undefined`
 * state for a session with no record. A failed delivery removes the record while it still holds
 * the attempted state's text, allowing a later call with that text to trigger delivery again.
 */
export function publishOnChange(
    deliver: FoldAuthorityDelivery,
    maxSessions: number,
): PluginFoldAuthority["publish"] {
    const published = new BoundedSessionMap<string>(maxSessions);
    return (warning, sessionId) => {
        const text = warning === undefined ? "" : formatConflictShort(warning);
        if (published.get(sessionId) === text) return;
        published.set(sessionId, text);
        const forget = () => {
            if (published.get(sessionId) === text) published.delete(sessionId);
        };
        deliver(warning, sessionId).then((delivered) => {
            if (!delivered) forget();
        }, forget);
    };
}

function authorityName(value: string): AuthorityName | undefined {
    return value === "eidnara" || value === "native" ? value : undefined;
}

const FOLD_AUTHORITY = "fold authority ";
const PENDING = "fold authority pending ";
const STALLED = ", summarizer stalled";
/** A stall that the daemon names, by the words behind it. */
const STALLS: readonly (readonly [string, string])[] = [
    ["(Eidnara off", "enabled is off in the user's file, so it makes no new summary"],
    [
        "(compaction off",
        `${COMPACTION_ENABLED_PATH} is off in the user's file, so it makes no new summary`,
    ],
    [
        "(configuration unread",
        "the user's file cannot be read or holds an unknown key, so no new summary is made until it is right",
    ],
    ["(the harness compacts", "another compaction is on, so it makes no new summary"],
];
const NO_MODEL = "its last pass found no summarizer model";
const LEGACY_STALL = "last history_summarizer: no fire: no_models";
const USER_CONFIG = "user config ";
const SESSION = "; session ";

const ENCODED = "encoded:";

function decodedPath(text: string): string | undefined {
    if (!text.startsWith(ENCODED)) return /\s/.test(text) ? undefined : text;
    try {
        const decoded = decodeURIComponent(text.slice(ENCODED.length));
        return /\p{Cc}/u.test(decoded) ? undefined : decoded;
    } catch {
        return undefined;
    }
}

export function parseDaemonFoldAuthority(summary: unknown): DaemonFoldAuthority {
    const unknown: DaemonFoldAuthority = { applied: "unknown", stalled: false };
    if (typeof summary !== "string" || !summary.startsWith(FOLD_AUTHORITY)) return unknown;
    const userConfigAt = summary.indexOf(`; ${USER_CONFIG}`);
    if (userConfigAt < 0) return unknown;
    const [appliedText = "", ...pendingParts] = summary
        .slice(FOLD_AUTHORITY.length, userConfigAt)
        .split("; ");
    const appliedName = appliedText.split(", ")[0] ?? "";
    const applied: DaemonFoldAuthority["applied"] =
        authorityName(appliedName) ??
        (appliedName.startsWith("unadopted") ? "unadopted" : "unknown");
    const pendingText = pendingParts.join("; ");
    const colon = pendingText.indexOf(": ");
    const target = pendingText.startsWith(PENDING)
        ? authorityName(pendingText.slice(PENDING.length, colon < 0 ? undefined : colon))
        : undefined;
    const pathStart = userConfigAt + 2 + USER_CONFIG.length;
    const pathEnd = summary.indexOf(SESSION, pathStart);
    const path = summary.slice(pathStart, pathEnd < 0 ? undefined : pathEnd);
    return {
        applied,
        pending: target && { target, reason: colon < 0 ? "" : pendingText.slice(colon + 2) },
        userConfigPath: pathEnd < 0 || path === "none" ? undefined : decodedPath(path),
        stalled:
            applied === "eidnara" &&
            (appliedText.startsWith(`eidnara${STALLED}`) || summary.includes(LEGACY_STALL)),
        stalledBy: STALLS.find(([named]) =>
            appliedText.startsWith(`eidnara${STALLED} ${named}`),
        )?.[1],
    };
}

/**
 * The daemon joins paths without normalizing them, so each `..` is followed, and `//` and `.` segments are removed, before
 * the roots compare. A root that stands is compared by its real path, since each side can name it through another link.
 */
function configRoot(path: string): string {
    const root = dirname(normalize(followParents(path)));
    return physicalIdentityPath(root) ?? root;
}

function pendingStep(reason: string): string {
    if (reason.startsWith("another binding is open")) return RESTART_OTHER_INSTANCES_STEP;
    if (reason.startsWith("the summarizer is busy")) {
        return "wait for the summarizer to finish, then restart this OpenCode instance";
    }
    return "keep other OpenCode instances on this session closed, then restart this one so it binds the session again";
}

/**
 * What a status says where the daemon serves the agent's drops and nobody but the harness summarizes. A daemon that names
 * a stalled summarizer goes by a configuration that has one, and it reads the file at each bind, so a summarizer that was
 * named since the startup can fold by now.
 */
export function editsAloneText(
    plugin: PluginFoldAuthority | undefined,
    harness: "OpenCode" | "Pi",
    summary: unknown,
): string | undefined {
    const isServed = /^fold authority (eidnara|unadopted \(intent eidnara\));/.test(
        String(summary),
    );
    if (!plugin?.editsAlone || !isServed || plugin.readDisk().kind === "eidnara") return undefined;
    return `Eidnara makes no summary here; the agent can drop tool output, and ${harness} compacts.`;
}

export function foldAuthorityStatus(
    plugin: PluginFoldAuthority,
    summary: unknown,
): FoldAuthorityStatus {
    const daemon = parseDaemonFoldAuthority(summary);
    const editsAlone = editsAloneText(plugin, "OpenCode", summary);
    daemon.stalled &&= editsAlone === undefined;
    const pending =
        daemon.pending && daemon.pending.target !== daemon.applied
            ? { ...daemon.pending, step: pendingStep(daemon.pending.reason) }
            : undefined;
    const rootMismatch =
        daemon.userConfigPath !== undefined &&
        plugin.userConfigPath !== undefined &&
        // Most often the two are spelled alike, and a sidebar asks at each poll.
        daemon.userConfigPath !== plugin.userConfigPath &&
        configRoot(daemon.userConfigPath) !== configRoot(plugin.userConfigPath);
    const warnings: string[] = [];
    const labels: string[] = [];
    if (pending) {
        warnings.push(
            `${AUTHORITY_PENDING_WARNING}. The daemon folds with ${daemon.applied} and applies ${pending.target} at the next bind while the session is quiescent (${pending.reason}); next step: ${pending.step}.`,
        );
        labels.push(`fold authority pending ${pending.target}: ${pending.step}`);
    }
    if (rootMismatch) {
        warnings.push(
            `${ROOT_MISMATCH_WARNING}: the daemon reads ${daemon.userConfigPath} and this plugin reads ${plugin.userConfigPath}; ${DAEMON_RESTART_STEP}.`,
        );
        labels.push(`${ROOT_MISMATCH_WARNING}: ${DAEMON_RESTART_STEP}`);
    }
    if (editsAlone !== undefined) labels.push(editsAlone);
    if (daemon.stalled)
        labels.push(
            `summarizer stalled at the last pass: ${daemon.stalledBy ?? "no summarizer model"}`,
        );
    return {
        startup: describeFoldAuthority(plugin.startup),
        applied: daemon.applied,
        pending,
        stalled: daemon.stalled,
        stalled_by: daemon.stalledBy,
        edits_alone: editsAlone,
        daemon_user_config: daemon.userConfigPath,
        plugin_user_config: plugin.userConfigPath,
        warnings,
        label: labels.length > 0 ? labels.join(" · ") : undefined,
    };
}

const APPLIED_TEXT: Record<FoldAuthorityStatus["applied"], string> = {
    eidnara: "Eidnara folds",
    native: "OpenCode's native compaction folds",
    unadopted: "not adopted yet; the session's first committed pass adopts it",
    unknown: "unknown (the daemon did not report it)",
};

function shownUserConfigPath(path: string | undefined): string {
    return path === undefined ? "unknown" : shownFilePath(path);
}

export function withDiskAuthority(
    status: FoldAuthorityStatus,
    plugin: PluginFoldAuthority,
): FoldAuthorityStatus {
    return { ...status, disk: describeFoldAuthority(plugin.readDisk()) };
}

/** Set `markdown: true` to make a Markdown renderer treat the on-disk description as literal text. */
export function formatFoldAuthorityLines(
    status: FoldAuthorityStatus,
    { markdown = false }: { markdown?: boolean } = {},
): string[] {
    const disk =
        status.disk === undefined
            ? undefined
            : markdown
              ? markdownCodeSpan(status.disk)
              : status.disk;
    const lines = [
        "### Fold Authority",
        ...(disk === undefined ? [] : [`- On disk: ${disk}`]),
        `- Plugin startup: ${status.startup}`,
    ];
    const applied = `- Daemon applied (session.status): ${APPLIED_TEXT[status.applied]}`;
    lines.push(status.edits_alone === undefined ? applied : `- ${status.edits_alone}`);
    if (status.pending) {
        lines.push(
            `- Pending: ${status.pending.target} (${status.pending.reason}); ${status.pending.step}`,
        );
    }
    if (status.stalled) {
        lines.push(
            `- Summarizer stalled: the session folds with Eidnara, and ${status.stalled_by ?? NO_MODEL}`,
        );
    }
    lines.push(
        `- User config: daemon ${shownUserConfigPath(status.daemon_user_config)}, plugin ${shownUserConfigPath(status.plugin_user_config)}`,
        ...status.warnings.map((warning) => `- ⚠ ${warning}`),
    );
    return lines;
}

export function reportFoldAuthority(
    plugin: PluginFoldAuthority,
    summary: unknown,
    sessionId: string,
): FoldAuthorityStatus {
    const status = foldAuthorityStatus(plugin, summary);
    plugin.publish(
        status.warnings.length > 0
            ? { disposition: "warn", reasons: status.warnings, unresolved: [] }
            : undefined,
        sessionId,
    );
    return status;
}
