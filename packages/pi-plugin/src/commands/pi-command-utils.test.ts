import { describe, expect, it } from "bun:test";

import {
    answerCommand,
    CTX_STATUS_CUSTOM_TYPE,
    type CtxStatusEntryData,
    type PiMessageSender,
    registerCtxStatusEntryRenderer,
    sendCtxStatusMessage,
} from "./pi-command-utils";

describe("eidnara-status entries", () => {
    it("appends model-invisible entry data instead of sending a message", () => {
        const appended: Array<{ customType: string; data: unknown }> = [];
        let sent = 0;
        const pi = {
            registerEntryRenderer() {},
            appendEntry(customType: string, data?: unknown) {
                appended.push({ customType, data });
            },
            sendMessage() {
                sent += 1;
            },
        } as unknown as PiMessageSender;

        registerCtxStatusEntryRenderer(pi);
        sendCtxStatusMessage(
            pi,
            { title: "Eidnara Embed", text: "Embedding history…", level: "info" },
            { completed: 2 },
        );

        expect(appended).toEqual([
            {
                customType: CTX_STATUS_CUSTOM_TYPE,
                data: {
                    title: "Eidnara Embed",
                    text: "Embedding history…",
                    level: "info",
                    details: { completed: 2 },
                },
            },
        ]);
        expect(sent).toBe(0);
    });

    it("registers one eidnara-status entry renderer and ignores malformed data", () => {
        let customType = "";
        let renderer:
            | ((entry: { data?: CtxStatusEntryData }, options: unknown, theme: unknown) => unknown)
            | undefined;
        const pi = {
            registerEntryRenderer(type: string, value: typeof renderer) {
                customType = type;
                renderer = value;
            },
            appendEntry() {},
        } as unknown as PiMessageSender;

        expect(registerCtxStatusEntryRenderer(pi)).toBe(true);
        expect(customType).toBe(CTX_STATUS_CUSTOM_TYPE);
        expect(renderer).toBeDefined();
        expect(renderer?.({ data: undefined }, { expanded: false }, {})).toBeUndefined();
    });

    it("draws an unstored text while the process has it, and the stored one from the session file", () => {
        type Drawn = { render(width: number): string[] } | undefined;
        type Renderer = (entry: { data: unknown }, options: unknown, theme: unknown) => Drawn;
        let renderer: Renderer | undefined;
        let appended: unknown;
        const pi = {
            registerEntryRenderer(_type: string, value: Renderer) {
                renderer = value;
            },
            appendEntry(_type: string, data?: unknown) {
                appended = data;
            },
        } as unknown as PiMessageSender;
        const host = { pi, drawsEntries: registerCtxStatusEntryRenderer(pi) };
        const ctx = { hasUI: true, mode: "tui" } as unknown as Parameters<typeof answerCommand>[1];
        const content = { title: "List", text: "a listed memory", stored: "not kept" };
        answerCommand(host, ctx, content, "listed");

        const plain = (_color: string, text: string) => text;
        const theme = { bold: (text: string) => text, fg: plain, bg: plain };
        const draw = (data: unknown) => renderer?.({ data }, {}, theme)?.render(80).join("\n");
        expect(draw(appended)).toContain("a listed memory");
        expect(draw(appended)).not.toContain("not kept");
        const reopened = draw(JSON.parse(JSON.stringify(appended)));
        expect(reopened).toContain("not kept");
        expect(reopened).not.toContain("a listed memory");
    });

    it("keeps statuses model-invisible on Pi 0.80.2 without entry renderers", () => {
        const appended: Array<{ customType: string; data: unknown }> = [];
        let sent = 0;
        const pi = {
            appendEntry(customType: string, data?: unknown) {
                appended.push({ customType, data });
            },
            sendMessage() {
                sent += 1;
            },
        } as unknown as PiMessageSender;

        expect(registerCtxStatusEntryRenderer(pi)).toBe(false);
        sendCtxStatusMessage(pi, { title: "Eidnara Status", text: "Ready" });

        expect(appended).toEqual([
            {
                customType: CTX_STATUS_CUSTOM_TYPE,
                data: { title: "Eidnara Status", text: "Ready" },
            },
        ]);
        expect(sent).toBe(0);
    });
});
