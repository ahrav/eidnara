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

export interface CtxStatusEntryData {
    title: string;
    text: string;
    level?: CtxStatusLevel;
    details?: unknown;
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
    const body = theme.fg("customMessageText", data.text);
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
    /**
     * What the log keeps in place of the text shown. `doctor --issue` posts the log, so a text that quotes the
     * user is left out; a failure is kept as it was written, and that report redacts it by its own rules.
     */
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
 * Answers a command in the session it was given in. Oh My Pi draws no entry of an extension's, so
 * there the text goes into a notification, and no entry is stored that nobody would see. The same holds
 * where a host has the method and the registration of our renderer failed.
 */
export function answerCommand(
    host: { pi: PiMessageSender; drawsEntries: boolean },
    ctx: Pick<ExtensionCommandContext, "hasUI" | "ui">,
    content: CtxStatusMessageContent,
    /** What the log keeps in place of the text, which can name a memory and quote the user. */
    logged: string,
    details?: unknown,
): void {
    if (host.drawsEntries) {
        sendCtxStatusMessage(host.pi, content, details, logged);
        return;
    }
    const level = content.level === "success" ? "info" : (content.level ?? "info");
    if (ctx.hasUI) ctx.ui.notify(content.text, level);
    sessionLog("pi-status", `${content.title}: ${logged}`);
}
