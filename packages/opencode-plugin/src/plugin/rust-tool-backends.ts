import { createHash } from "node:crypto";
import type { SummarySearch } from "../tools/eidnara-search/session-summaries";

export interface RustNoteToolRequest {
    /** The host assigns this MCP tool-use ID. */
    commandId?: string;
    sessionId: string;
    projectRoot?: string;
    projectPath?: string;
    memoryProject?: string;
    action: "write" | "read" | "update" | "dismiss";
    content?: string;
    surfaceCondition?: string;
    filter?: "all" | "active" | "pending" | "ready" | "dismissed";
    limit?: number;
    offset?: number;
    noteId?: number;
}

export function toolCallIdFromContext(context: unknown): string | undefined {
    if (context === null || typeof context !== "object") return undefined;
    const record = context as Record<string, unknown>;
    for (const field of [
        "callID",
        "callId",
        "toolUseId",
        "toolCallId",
        "tool_use_id",
        "tool_call_id",
    ]) {
        const value = record[field];
        if (typeof value === "string" && value.trim()) return value.trim();
    }
    return undefined;
}

/** The daemon rejects facade and agent-drop command ids above this many bytes. */
const MAX_COMMAND_ID_BYTES = 128;

/** A deterministic hash gives retries the same bounded id. */
export function boundedCommandId(id: string): string {
    if (Buffer.byteLength(id) <= MAX_COMMAND_ID_BYTES) return id;
    return `oc-${createHash("sha256").update(id).digest("hex")}`;
}

export interface RustToolBackends {
    reduce?: (args: {
        sessionId: string;
        projectRoot?: string;
        drop: string;
        commandId: string;
    }) => Promise<unknown>;
    note?: (args: RustNoteToolRequest) => Promise<unknown>;
    summaries?: SummarySearch;
}

export class RustToolSessionDeletedError extends Error {
    /** `isHeld` says that the session came back, and that its earlier deletion is not confirmed. */
    constructor(readonly isHeld = false) {
        super("Session was deleted before the Rust tool could run.");
        this.name = "RustToolSessionDeletedError";
    }
}

/** A read of a session that came back, whose earlier deletion is not confirmed, and for which nothing names one folder. */
export class SessionFolderUnknownError extends Error {
    constructor() {
        super(
            "Eidnara could not learn from OpenCode which folder this session is in, and an earlier deletion of the session is not confirmed, so no memory was searched or read. Call the tool again.",
        );
        this.name = "SessionFolderUnknownError";
    }
}

export function isRustToolSessionDeletedError(error: unknown): boolean {
    return error instanceof RustToolSessionDeletedError;
}

export function isRustAuthorityDrainingError(error: unknown): boolean {
    let current = error;
    for (let depth = 0; depth < 3; depth += 1) {
        if (!current || typeof current !== "object") break;
        const record = current as {
            code?: unknown;
            cause?: unknown;
            error?: unknown;
            result?: unknown;
        };
        if (record.code === "authority_draining") return true;
        current = record.cause ?? record.error ?? record.result;
    }
    return error instanceof Error && error.message.includes("authority_draining");
}
