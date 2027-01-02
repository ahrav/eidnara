import { ANTI_MEMORY_CATEGORY } from "../../shared/kernel-client/anti-memory";
import type { ImitatedArgRule, ImitatedArgsSchema } from "../unwrap-imitated-reduced-args";
import {
    EIDNARA_MEMORY_ACTIONS,
    EIDNARA_MEMORY_DISPUTE_EVENTS,
    type EidnaraMemoryAction,
} from "./types";

/** Positive-memory categories the tool accepts. The daemon stores a category as text, so the plugins alone refuse one. */
export const V2_MEMORY_CATEGORIES = [
    "PROJECT_RULES",
    "ARCHITECTURE",
    "CONSTRAINTS",
    "CONFIG_VALUES",
    "NAMING",
] as const;

/** A result of an investigation, which carries what showed it. The daemon holds a frozen copy of the positive list, so this category stands apart from it. */
export const FINDING_CATEGORY = "FINDING";

/** Every category a write may carry: the positive taxonomy plus the finding and the anti-memory category. */
export const WRITABLE_MEMORY_CATEGORIES = [
    ...V2_MEMORY_CATEGORIES,
    FINDING_CATEGORY,
    ANTI_MEMORY_CATEGORY,
] as const;

/** One gloss per positive category; the `Record` key type fails to compile when the taxonomy changes without it. */
const V2_MEMORY_CATEGORY_GLOSS: Record<(typeof V2_MEMORY_CATEGORIES)[number], string> = {
    PROJECT_RULES: "project conventions",
    ARCHITECTURE: "design decisions",
    CONSTRAINTS: "requirements and limits",
    CONFIG_VALUES: "settings and operational values",
    NAMING: "names and terminology",
};

const POSITIVE_CATEGORY_LINE = V2_MEMORY_CATEGORIES.map(
    (category) => `${category} (${V2_MEMORY_CATEGORY_GLOSS[category]})`,
).join(", ");

export const EIDNARA_MEMORY_TOOL_NAME = "eidnara_memory";
/** The lineage that a `create` names. A revise and a merge keep their targets' lineage and advance `source_revision`. */
export const EIDNARA_MEMORY_SOURCE_ID = "eidnara_memory";
/** The schema's `evidence` description in both harnesses. */
export const EIDNARA_MEMORY_EVIDENCE_DESCRIPTION =
    "What showed this finding: a command and its output, a file and its line, or a test. Required for category FINDING.";
/** The schema's `forProject` description in both harnesses. */
export const FOR_PROJECT_DESCRIPTION =
    "true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too";
/** What a memory of this tool is served for, and what the user is to hear of it. The full and the light description both carry it. */
export const WRITTEN_MEMORY_NOTE =
    "A memory written here is stored for eidnara_search, as labeled model inference. It has no line of its own in <project-memory>: the user's own statement of a rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on. Tell the user so when they ask you to remember a rule.";
export const EIDNARA_MEMORY_DESCRIPTION = `Durable project memories shared across sessions, served by the memory daemon.

Memories are addressed by object id (mem_<32hex>). revise and merge supersede their targets with one new object and return its id; no token is passed. A result starting with "Error:" names the memory state and what to do next.

Actions:
- create: content + category, or antiMemory.
- get: up to 20 object ids; hidden and missing objects read the same, so the store can still keep the text of an id in missingObjectIds.
- revise: objectId + content/category or antiMemory.
- archive: objectId; applied means hidden. No action of this tool removes text from the store.
- merge: objectIds into one survivor + content/category or antiMemory.

A memory that rests on the user's own statement or approval takes no revise, archive or merge from this tool: the daemon refuses it and writes nothing.
A memory that memory capture recorded and that is kept for search takes no new text, reason or evidence and no merge. The refusal says what you can do instead: when it can be archived, and for a revise also when it can be filed under another category; a pasted block takes no new category.

Positive categories (exact names): ${POSITIVE_CATEGORY_LINE}.
${FINDING_CATEGORY}: a result of an investigation, kept with what showed it; give \`evidence\`.
${ANTI_MEMORY_CATEGORY} requires antiMemory, not content. Do not invent category names.

${WRITTEN_MEMORY_NOTE} Agent calls to approve/enforce are rejected.`;

/** Appended to the description when the allowlist admits `dispute`. */
const EIDNARA_MEMORY_DISPUTE_DESCRIPTION = `
dispute: objectId + event (mark_disputed or contradict) + evidenceId, or path + gitObjectId, or both. It marks a served memory disputed or contradicted and cites evidence: a live evidence id of this project, which the daemon checks is live, or a relative repository path at a 40- or 64-character lowercase hex git object id, whose form the daemon checks but whose existence it does not. It can only lower the memory's standing. A memory that rests on the user's own statement or approval, and the record that approves it, takes no dispute from this tool: the daemon refuses it (admission_policy) and writes nothing. A dispute on an approval demotes the memories that rest on it only from the user's command. The result names the applied disposition and whether served visibility changed.`;

/** Appended to the description when the allowlist admits `candidates`. */
const EIDNARA_MEMORY_CANDIDATES_DESCRIPTION = `
candidates: objectId, with optional after (a prior page's next) and limit (1 to 64). A read listing published sources whose text overlaps the memory lexically, each with the dispute form that would confirm it. An overlap is not a judgment. A page may hold fewer rows than its limit while next is set; keep paging with next until it is null.`;

/** How the agent treats a confirm form, by whether the allowlist admits `dispute`. */
const EIDNARA_MEMORY_CANDIDATES_FILE_FORM =
    " A row names no readable source, so file a form only for a conflicting source you read yourself in this session, and otherwise report the candidate to the user.";
const EIDNARA_MEMORY_CANDIDATES_REPORT_FORM =
    " This tool does not file disputes here, so report a candidate and its form to the user.";

/** `a, b, or c`: how the schema's `action` field names the admitted actions. */
export function actionList(actions: readonly EidnaraMemoryAction[]): string {
    if (actions.length < 2) return actions.join("");
    return `${actions.slice(0, -1).join(", ")}, or ${actions[actions.length - 1]}`;
}

/** The schema's `objectId` description, for the actions a caller exposes. */
export function objectIdDescription(actions: readonly EidnaraMemoryAction[]): string {
    const more = (["dispute", "candidates"] as const).filter((action) => actions.includes(action));
    return ["Object id for revise/archive", ...more].join("/");
}

/** The tool description for the actions a caller exposes, on an install whose user file names a person or names nobody. */
export function eidnaraMemoryDescription(
    actions: readonly EidnaraMemoryAction[],
    namesPerson = false,
): string {
    let description = EIDNARA_MEMORY_DESCRIPTION;
    if (actions.includes("candidates")) {
        description = `${description}\n${EIDNARA_MEMORY_CANDIDATES_DESCRIPTION}${
            actions.includes("dispute")
                ? EIDNARA_MEMORY_CANDIDATES_FILE_FORM
                : EIDNARA_MEMORY_CANDIDATES_REPORT_FORM
        }`;
    }
    if (actions.includes("dispute")) {
        description = `${description}\n${EIDNARA_MEMORY_DISPUTE_DESCRIPTION}`;
    }
    if (namesPerson)
        description = `${description}\n\nWhere this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.`;
    return description;
}
export const GET_MAX_CLAIMS = 20;
/** Byte budget for the memories a get response serializes, matching the ~16 KiB scale of eidnara_search's 4096-token render budget; entries past the budget are elided and reported. */
export const EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES = 16 * 1024;
/** Merge emits one `supersede_decision` per target; the cap keeps a schema-valid request from failing only at the daemon's envelope limit. */
export const MERGE_MAX_TARGETS = 20;

export const EIDNARA_MEMORY_ANTI_MEMORY_RULE: ImitatedArgRule = {
    type: "object",
    fields: {
        trigger: "string",
        rejectedStrategy: "string",
        rejectionReason: "string",
    },
    optionalFields: {
        saferAlternative: "string",
        preconditions: "string",
        attemptedApproach: "string",
        observedFailure: "string",
        rootCause: "string",
        recovery: "string",
        nonApplicableWhen: "string",
        expiresAt: "number",
    },
};

/** How each `eidnara_memory` argument is recovered from a reduced-args wrapper; every host registers the tool against this one table. */
export const EIDNARA_MEMORY_UNWRAP_RULES: ImitatedArgsSchema = {
    action: { type: "enum", values: EIDNARA_MEMORY_ACTIONS },
    content: "string",
    category: { type: "enum", values: WRITABLE_MEMORY_CATEGORIES },
    antiMemory: EIDNARA_MEMORY_ANTI_MEMORY_RULE,
    objectId: "string",
    objectIds: { type: "array", items: "string", maxItems: 20 },
    reason: "string",
    evidence: { type: "nullable", rule: "string" },
    forProject: "boolean",
    event: { type: "enum", values: EIDNARA_MEMORY_DISPUTE_EVENTS },
    evidenceId: "string",
    path: "string",
    gitObjectId: "string",
    after: { type: "nullable", rule: "string" },
    limit: "number",
};
