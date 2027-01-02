import type { SessionDirectoryResolver } from "../../hooks/context/session-directory";
import type { KernelClientResolver } from "../../shared/kernel-client";
import type { AntiMemoryPayload } from "../../shared/kernel-client/anti-memory";
import type { Answers } from "../../shared/request-answers";
import type { ImitatedReducedArgs } from "../unwrap-imitated-reduced-args";

export const EIDNARA_MEMORY_ACTIONS = [
    "create",
    "get",
    "revise",
    "archive",
    "merge",
    "dispute",
    "candidates",
] as const;

export type EidnaraMemoryAction = (typeof EIDNARA_MEMORY_ACTIONS)[number];

/** The actions both harnesses expose unless a caller names others: `dispute` is admitted only by an explicit allowlist, `candidates` also by {@link eidnaraMemoryActions}. */
export const EIDNARA_MEMORY_DEFAULT_ACTIONS: readonly EidnaraMemoryAction[] =
    EIDNARA_MEMORY_ACTIONS.filter((action) => action !== "dispute" && action !== "candidates");

/** Enabling `memory_reviewer` in the harness configuration also registers `candidates`. The daemon uses its own configuration to determine whether it serves `candidates` requests. */
export function eidnaraMemoryActions(config: {
    contradiction_candidates?: { enabled: boolean };
    memory_reviewer?: { enabled: boolean };
}): EidnaraMemoryAction[] {
    return config.contradiction_candidates?.enabled === true ||
        config.memory_reviewer?.enabled === true
        ? [...EIDNARA_MEMORY_DEFAULT_ACTIONS, "candidates"]
        : [...EIDNARA_MEMORY_DEFAULT_ACTIONS];
}

/** The events a `dispute` files; both must cite evidence. */
export const EIDNARA_MEMORY_DISPUTE_EVENTS = ["mark_disputed", "contradict"] as const;

const EIDNARA_MEMORY_READ_ACTIONS: ReadonlySet<EidnaraMemoryAction> = new Set([
    "get",
    "candidates",
]);

/** Whether `action` commits through the kernel rather than reading from it. */
export function isEidnaraMemoryMutation(action: EidnaraMemoryAction): boolean {
    return !EIDNARA_MEMORY_READ_ACTIONS.has(action);
}

export interface EidnaraMemoryArgs extends ImitatedReducedArgs {
    action?: EidnaraMemoryAction;
    content?: string;
    category?: string;
    antiMemory?: AntiMemoryPayload;
    /** The one target of `revise`, `archive`, `dispute`, or `candidates`. */
    objectId?: string;
    /** The `next` cursor of a prior `candidates` page. */
    after?: string | null;
    /** The `candidates` page size, 1 to 64. */
    limit?: number;
    /** The `dispute` event: one of `EIDNARA_MEMORY_DISPUTE_EVENTS`. */
    event?: string;
    /** A live Kernel evidence id the `dispute` cites. */
    evidenceId?: string;
    /** A repository path the `dispute` cites, with `gitObjectId`. */
    path?: string;
    gitObjectId?: string;
    /** `get` targets; for `merge`, the objects folded into one survivor. */
    objectIds?: string[];
    reason?: string;
    /** What showed a finding; stored as the rationale, ahead of `reason`. */
    evidence?: string;
    /** Whether a `create`, or a change of a memory of the project, is for the whole project; read on a route that names a person. */
    forProject?: boolean;
}

export type { KernelClientResolver };

export interface EidnaraMemoryToolDeps {
    kernelClient: KernelClientResolver;
    resolveProjectPath: (directory: string) => string | undefined;
    /** Pins the same route root used by every daemon call for one session. */
    resolveSessionDirectory?: SessionDirectoryResolver;
    allowedActions?: EidnaraMemoryAction[];
    /** Why capture is off by what the plugin knows, or `undefined` while it is on, for a session whose text goes to the daemon under the `route` of a directory. */
    captureOff?: (sessionId: string, route: string) => string | undefined;
    /** Whether the user's file names a person, for the description and the schema alone. */
    namesPerson?: boolean;
    /** What a write says that a call of the session makes, where the user lists a tool. */
    answersAt?: (sessionId: string, callId: string | undefined) => Promise<Answers>;
}
