import type { ToolDefinition } from "@earendil-works/pi-coding-agent";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { MemoryInputError } from "@eidnara/opencode/shared/kernel-client/anti-memory";
import { CANDIDATES_PAGE_MAX } from "@eidnara/opencode/shared/kernel-client/wire";
import {
    actionList,
    EIDNARA_MEMORY_EVIDENCE_DESCRIPTION,
    EIDNARA_MEMORY_TOOL_NAME,
    EIDNARA_MEMORY_UNWRAP_RULES,
    eidnaraMemoryDescription,
    FOR_PROJECT_DESCRIPTION,
    objectIdDescription,
    WRITABLE_MEMORY_CATEGORIES,
} from "@eidnara/opencode/tools/eidnara-memory/constants";
import { executeEidnaraMemory } from "@eidnara/opencode/tools/eidnara-memory/execute";
import {
    EIDNARA_MEMORY_ACTIONS,
    EIDNARA_MEMORY_DEFAULT_ACTIONS,
    EIDNARA_MEMORY_DISPUTE_EVENTS,
    type EidnaraMemoryAction,
    type EidnaraMemoryArgs,
    isEidnaraMemoryMutation,
    type KernelClientResolver,
} from "@eidnara/opencode/tools/eidnara-memory/types";
import {
    assertEidnaraMemoryWriteShape,
    requireTaxonomyCategory,
} from "@eidnara/opencode/tools/eidnara-memory/write-shape";
import { unwrapImitatedReducedArgs } from "@eidnara/opencode/tools/unwrap-imitated-reduced-args";
import { type Static, Type } from "typebox";
import type { StepAnswers } from "../rust-tool-backends";

const AntiMemorySchema = Type.Object(
    {
        trigger: Type.String(),
        rejectedStrategy: Type.String(),
        rejectionReason: Type.String(),
        saferAlternative: Type.Optional(Type.Union([Type.String(), Type.Null()])),
        preconditions: Type.Optional(Type.Union([Type.String(), Type.Null()])),
        attemptedApproach: Type.Optional(Type.Union([Type.String(), Type.Null()])),
        observedFailure: Type.Optional(Type.Union([Type.String(), Type.Null()])),
        rootCause: Type.Optional(Type.Union([Type.String(), Type.Null()])),
        recovery: Type.Optional(Type.Union([Type.String(), Type.Null()])),
        nonApplicableWhen: Type.Optional(Type.Union([Type.String(), Type.Null()])),
        expiresAt: Type.Optional(
            Type.Union([Type.Number(), Type.Null()], {
                description:
                    "Epoch ms after which the warning stops surfacing; omitted writes default to 90 days out",
            }),
        ),
    },
    {
        description:
            "Rejected-approach payload. Required with category REJECTED_APPROACH, and content must be omitted; invalid with any other category.",
    },
);

/**
 * The actor every Pi `eidnara_memory` write records. The daemon does not verify
 * it against the binding, and it enters the operation key, so a Pi tool call
 * retried across the change from `agent:opencode` lands as a new write.
 */
export const PI_EIDNARA_MEMORY_ACTOR = "agent:pi";

const SHARED_PARAMS = {
    content: Type.Optional(Type.String({ description: "Memory content for create/revise/merge" })),
    category: Type.Optional(
        Type.String({
            enum: WRITABLE_MEMORY_CATEGORIES,
            description: `Memory category for create/revise/merge: ${WRITABLE_MEMORY_CATEGORIES.join(", ")}.`,
        }),
    ),
    antiMemory: Type.Optional(AntiMemorySchema),
    objectIds: Type.Optional(
        Type.Array(Type.String(), {
            maxItems: 20,
            description: "Object ids for get, or the objects merge folds into one survivor",
        }),
    ),
    reason: Type.Optional(Type.String({ description: "Lifecycle-change reason" })),
    evidence: Type.Optional(Type.String({ description: EIDNARA_MEMORY_EVIDENCE_DESCRIPTION })),
};

/** The fields only `dispute` reads; exposed exactly when the allowlist admits it. */
const DISPUTE_PARAMS = {
    event: Type.Optional(
        Type.String({
            enum: [...EIDNARA_MEMORY_DISPUTE_EVENTS],
            description: "dispute event: mark_disputed or contradict",
        }),
    ),
    evidenceId: Type.Optional(Type.String({ description: "Live evidence id a dispute cites" })),
    path: Type.Optional(
        Type.String({ description: "Relative repository path a dispute cites, with gitObjectId" }),
    ),
    gitObjectId: Type.Optional(
        Type.String({ description: "40- or 64-character lowercase hex git object id for path" }),
    ),
};

/** The paging fields only `candidates` reads; exposed exactly when the allowlist admits it. */
const CANDIDATES_PARAMS = {
    after: Type.Optional(
        Type.Union([Type.String(), Type.Null()], {
            description: "The next cursor of a prior candidates page",
        }),
    ),
    limit: Type.Optional(
        Type.Integer({
            minimum: 1,
            maximum: CANDIDATES_PAGE_MAX,
            description: `candidates page size, 1 to ${CANDIDATES_PAGE_MAX}`,
        }),
    ),
};

/** Exposed where the user's file names a person. */
const FOR_PROJECT_PARAM = {
    forProject: Type.Optional(Type.Boolean({ description: FOR_PROJECT_DESCRIPTION })),
};

/** The `action` field lists exactly the actions the tool admits. */
function paramsSchema(actions: readonly EidnaraMemoryAction[], namesPerson = false) {
    return Type.Object(
        {
            action: Type.Optional(
                Type.String({ enum: [...actions], description: actionList(actions) }),
            ),
            ...SHARED_PARAMS,
            objectId: Type.Optional(Type.String({ description: objectIdDescription(actions) })),
            ...(actions.includes("candidates") ? CANDIDATES_PARAMS : {}),
            ...(actions.includes("dispute") ? DISPUTE_PARAMS : {}),
            ...(namesPerson ? FOR_PROJECT_PARAM : {}),
        },
        { additionalProperties: true },
    );
}

type ParamsSchema = ReturnType<typeof paramsSchema>;
type EidnaraMemoryParams = Static<ParamsSchema>;

function ok(text: string) {
    return { content: [{ type: "text" as const, text }], details: undefined };
}

function err(text: string) {
    return {
        content: [{ type: "text" as const, text }],
        details: undefined,
        isError: true,
    };
}

export interface EidnaraMemoryToolDeps {
    /** Resolves the client bound to the calling session and filesystem project root. */
    kernelClient: KernelClientResolver;
    resolveProjectPath: (directory: string) => string | undefined;
    /** The actions the tool admits; the default excludes `dispute` and `candidates`, as in OpenCode. */
    allowedActions?: readonly EidnaraMemoryAction[];
    /** Why capture is off by what was loaded for the project at `projectRoot`, or `undefined` while it is on. */
    captureOff?: (projectRoot: string) => string | undefined;
    /** Whether the user's file names a person, for the description and the schema alone. */
    namesPerson?: boolean;
    answersAt?: StepAnswers;
}

export function createEidnaraMemoryTool(deps: EidnaraMemoryToolDeps): ToolDefinition<ParamsSchema> {
    const actions = deps.allowedActions ?? EIDNARA_MEMORY_DEFAULT_ACTIONS;
    return {
        name: EIDNARA_MEMORY_TOOL_NAME,
        label: "Eidnara: Memory",
        description: eidnaraMemoryDescription(actions, deps.namesPerson),
        parameters: paramsSchema(actions, deps.namesPerson),
        // No script calls it: its write would follow a listed tool's text with no answer of the model between them.
        exposure: "model-only",
        prepareArguments(raw) {
            if (raw === null || typeof raw !== "object" || Array.isArray(raw)) {
                throw new MemoryInputError("eidnara_memory arguments must be an object");
            }
            const params = unwrapImitatedReducedArgs(raw, ["action"], EIDNARA_MEMORY_UNWRAP_RULES);
            // Pi's schema error omits enum choices. Report the domain error before validation.
            if ("category" in params && typeof params.category === "string") {
                requireTaxonomyCategory(params.category);
            }
            // Pi validates the complete schema immediately after argument preparation.
            return params as EidnaraMemoryParams;
        },
        async execute(toolCallId, rawParams, signal, _onUpdate, ctx) {
            try {
                let params = rawParams as EidnaraMemoryParams & EidnaraMemoryArgs;
                params = unwrapImitatedReducedArgs(params, ["action"], EIDNARA_MEMORY_UNWRAP_RULES);
                const rawAction = (params as { action?: unknown }).action;
                if (rawAction === "approve" || rawAction === "enforce") {
                    return err(
                        "Error: approve and enforce are human-host-owned commands, not agent actions.",
                    );
                }
                // EIDNARA_MEMORY_ACTIONS bounds the actions a caller can authorize through the allowlist.
                if (
                    typeof rawAction !== "string" ||
                    !(EIDNARA_MEMORY_ACTIONS as readonly string[]).includes(rawAction) ||
                    !(actions as readonly string[]).includes(rawAction)
                ) {
                    return err(
                        `Error: Action '${String(rawAction)}' is not allowed in this context.`,
                    );
                }
                const action = rawAction as EidnaraMemoryAction;
                const args: EidnaraMemoryArgs = { ...params, action };
                assertEidnaraMemoryWriteShape(args);
                const projectIdentity = deps.resolveProjectPath(ctx.cwd);
                if (!projectIdentity) {
                    return err("Error: Could not resolve project identity for memory action.");
                }
                const sessionId = ctx.sessionManager.getSessionId();
                if (!sessionId) {
                    return err("Error: eidnara_memory requires an active session.");
                }
                if (!toolCallId && isEidnaraMemoryMutation(action)) {
                    return err(
                        "Error: eidnara_memory mutation requires a stable tool-call identity.",
                    );
                }
                const projectRoot = resolveProjectRootDirectory(ctx.cwd);
                const client = deps.kernelClient({ sessionId, projectRoot });
                if (isEidnaraMemoryMutation(action))
                    client.answers = await deps.answersAt?.(ctx, projectRoot, toolCallId);
                const text = await executeEidnaraMemory({
                    client,
                    args,
                    action,
                    identity: { sessionId, toolCallId: toolCallId || "read" },
                    actor: PI_EIDNARA_MEMORY_ACTOR,
                    disputeAdmitted: actions.includes("dispute"),
                    captureOff: () => deps.captureOff?.(projectRoot),
                    ...(signal ? { signal } : {}),
                });
                return text.startsWith("Error:") ? err(text) : ok(text);
            } catch (error) {
                if (error instanceof MemoryInputError) {
                    return err(`Error: ${error.message}`);
                }
                throw error;
            }
        },
    };
}
