import type {
    CustomEntry,
    ExtensionAPI,
    ExtensionCommandContext,
    Theme,
} from "@earendil-works/pi-coding-agent";
import { Box, type Component, Text } from "@earendil-works/pi-tui";
import { sessionLog } from "@eidnara/opencode/shared/logger";

export const CTX_STATUS_CUSTOM_TYPE = "eidnara-status";

export type CtxStatusLevel = "info" | "success" | "warning" | "error";

/**
 * Holds a text that an entry shows and the session does not store. Pi writes its session file, its exports and its
 * shares as JSON, which leaves a symbol out. A plugin that is loaded again in the same process finds it by this name.
 */
const SHOWN_TEXT: unique symbol = Symbol.for("eidnara.pi.shown-text");

export interface CtxStatusEntryData {
    title: string;
    text: string;
    level?: CtxStatusLevel;
    details?: unknown;
    [SHOWN_TEXT]?: string;
}

/** What the terminal draws of an entry: its unstored text while this process has it, else the stored one. */
export function shownEntryText(data: CtxStatusEntryData): string {
    return data[SHOWN_TEXT] ?? data.text;
}

export type CtxStatusMessageContent = CtxStatusEntryData;

type CtxStatusEntryRenderer = (
    entry: CustomEntry<CtxStatusEntryData>,
    options: { expanded: boolean },
    theme: Theme,
) => Component | undefined;

type PiEntryRendererRegistration = {
    registerEntryRenderer?: <T = unknown>(
        customType: string,
        renderer: (
            entry: CustomEntry<T>,
            options: { expanded: boolean },
            theme: Theme,
        ) => Component | undefined,
    ) => void;
};

export type PiMessageSender = Pick<ExtensionAPI, "appendEntry"> & PiEntryRendererRegistration;

export function resolveSessionId(ctx: ExtensionCommandContext): string | undefined {
    const sm = ctx.sessionManager;
    const getSessionId = (sm as { getSessionId?: () => string | undefined }).getSessionId;
    if (typeof getSessionId !== "function") return undefined;
    try {
        const id = getSessionId.call(sm);
        return typeof id === "string" && id.length > 0 ? id : undefined;
    } catch {
        return undefined;
    }
}

function statusTitleColor(level: CtxStatusLevel | undefined) {
    switch (level) {
        case "success":
            return "success" as const;
        case "warning":
            return "warning" as const;
        case "error":
            return "error" as const;
        default:
            return "accent" as const;
    }
}

const renderCtxStatusEntry: CtxStatusEntryRenderer = (entry, _options, theme) => {
    const data = entry?.data;
    if (
        !data ||
        typeof data !== "object" ||
        typeof data.title !== "string" ||
        typeof data.text !== "string"
    ) {
        return undefined;
    }

    const title = theme.bold(theme.fg(statusTitleColor(data.level), `[${data.title}]`));
    const body = theme.fg("customMessageText", shownEntryText(data));
    const box = new Box(1, 0, (text) => theme.bg("customMessageBg", text));
    box.addChild(new Text(`${title}\n${body}`));
    return box;
};

export function registerCtxStatusEntryRenderer(pi: PiMessageSender): boolean {
    if (typeof pi.registerEntryRenderer !== "function") return false;
    try {
        pi.registerEntryRenderer<CtxStatusEntryData>(CTX_STATUS_CUSTOM_TYPE, renderCtxStatusEntry);
        return true;
    } catch {
        return false;
    }
}

export function sendCtxStatusMessage(
    pi: PiMessageSender,
    content: CtxStatusMessageContent,
    details?: unknown,
    /** What the log keeps in place of the text shown, where that quotes the user. */
    logged = content.text,
): void {
    const data: CtxStatusEntryData = {
        ...content,
        details: details ?? content.details,
    };

    if (typeof pi.appendEntry === "function") {
        pi.appendEntry<CtxStatusEntryData>(CTX_STATUS_CUSTOM_TYPE, data);
    }
    sessionLog("pi-status", `${content.title}: ${logged}`);
}

/**
 * Print mode draws no entry, so there a command's answer goes to standard error, and one that
 * reports a failure sets the exit status. Returns whether it wrote.
 */
export function printAnswer(
    ctx: Pick<ExtensionCommandContext, "mode">,
    content: Pick<CtxStatusEntryData, "text" | "level">,
): boolean {
    if (ctx.mode !== "print") return false;
    process.stderr.write(`${content.text}\n`);
    if (content.level === "error") process.exitCode = 1;
    return true;
}

/** Answers a command whose answer the session keeps as an entry, and print mode on standard error. */
export function sendCommandAnswer(
    pi: PiMessageSender,
    ctx: Pick<ExtensionCommandContext, "mode">,
    content: CtxStatusMessageContent,
    details?: unknown,
): void {
    printAnswer(ctx, content);
    sendCtxStatusMessage(pi, content, details);
}

/**
 * Answers a command in the session it was given in. Where Pi did not register our renderer, the text
 * goes into a notification, and no entry is stored that nobody would see.
 *
 * `stored` is what the terminal session keeps in place of a text that is not for its exports. RPC sees a
 * notification, print mode reads stderr, and neither appends an entry for such a text. JSON keeps the text in its event.
 */
export function answerCommand(
    host: { pi: PiMessageSender; drawsEntries: boolean },
    ctx: Pick<ExtensionCommandContext, "hasUI" | "ui" | "mode">,
    { stored, ...content }: CtxStatusMessageContent & { stored?: string },
    /** What the log keeps in place of the text, which can name a memory and quote the user. */
    logged: string,
    details?: unknown,
): void {
    if (printAnswer(ctx, content) && stored !== undefined) {
        sessionLog("pi-status", `${content.title}: ${logged}`);
        return;
    }
    if (host.drawsEntries && (stored === undefined || ctx.mode !== "rpc")) {
        const entry =
            stored === undefined || ctx.mode === "json"
                ? content
                : { ...content, text: stored, [SHOWN_TEXT]: content.text };
        sendCtxStatusMessage(host.pi, entry, details, logged);
        return;
    }
    const level = content.level === "success" ? "info" : (content.level ?? "info");
    if (ctx.hasUI) ctx.ui.notify(content.text, level);
    sessionLog("pi-status", `${content.title}: ${logged}`);
}
