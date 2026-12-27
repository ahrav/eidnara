import { describe, expect, it, spyOn } from "bun:test";

import cap from "./__fixtures__/window-cap.json";
import * as moduleWire from "./module-wire";
import { encodeOpenCodeMessagesToCk } from "./module-wire";
import { encodeOpenCodeWindowToCk } from "./opencode-transform-adapter";
import { copyWindow, inspectReferenceableMessages } from "./transform-capture";
import { openCodeMessageSize, openCodeSlotSizes, type TransformWindowSize } from "./window-cap";

function sizeAlone(host: readonly unknown[], index: number): TransformWindowSize | undefined {
    const message = copyWindow(host, index, index + 1);
    const inspection = message && inspectReferenceableMessages(message);
    if (!message || !inspection?.ok) return undefined;
    return openCodeMessageSize(message[0]);
}

/** Parity messages repeated across several measured runs, each with escaped and multi-byte text. */
function mixedHost(count: number): unknown[] {
    return Array.from({ length: count }, (_, index) => {
        const parity = cap.parity.opencode[index % cap.parity.opencode.length];
        const message = structuredClone(parity?.message) as { parts: unknown[] };
        message.parts.push({
            id: `p${index}`,
            type: "text",
            text: `"${index}"\n\u0001 \u00e9 ${"x".repeat(index)}`,
        });
        return message;
    });
}

describe("OpenCode window-cap size", () => {
    it("counts the daemon's blocks and bounds its bytes for every parity message", () => {
        for (const [index, parity] of cap.parity.opencode.entries()) {
            expect(encodeOpenCodeMessagesToCk([parity.message])[0]).toEqual(parity.ingress);
            const size = openCodeMessageSize(parity.message);
            expect({ index, blocks: size.blocks }).toEqual({ index, blocks: parity.blocks });
            expect(size.bytes).toBeGreaterThanOrEqual(parity.bytes);
        }
    });

    it("counts a window behind OpenCode's own compaction as the daemon does, and an older summary beside it", () => {
        const typed = (id: string) => ({
            info: { id, role: "user" },
            parts: [{ id: `${id}-p`, type: "text", text: `text of ${id}` }],
        });
        const compaction = (id: string) => [
            {
                info: { id, role: "user" },
                parts: [{ id: `${id}-p`, type: "compaction", auto: true }],
            },
            {
                info: { id: `${id}-sum`, role: "assistant", summary: true, finish: "stop" },
                parts: [{ id: `${id}-s`, type: "text", text: "what came before" }],
            },
        ];
        const plugin = (rows: unknown[]) =>
            rows.reduce<number>((sum, row) => sum + openCodeMessageSize(row).blocks, 0);
        const daemon = (rows: unknown[]) =>
            encodeOpenCodeWindowToCk(rows).reduce(
                (sum, { ck }) => sum + (ck as { content: unknown[] }).content.length,
                0,
            );
        const once = [...compaction("c1"), typed("u1"), typed("u2")];
        expect([plugin(once), daemon(once)]).toEqual([3, 3]);
        const twice = [...compaction("c2"), typed("u1"), ...compaction("c1"), typed("u2")];
        expect([plugin(twice), daemon(twice)]).toEqual([4, 3]);
    });

    it("gives each slot of an oldest-first walk the size its own inspection gives it", () => {
        const host = mixedHost(100);
        const sizeOf = openCodeSlotSizes(host);
        for (const index of host.keys())
            expect({ index, size: sizeOf(index) }).toEqual({ index, size: sizeAlone(host, index) });
    });

    it("encodes each slot of a walk once, and none that the walk does not ask for", () => {
        const host = mixedHost(100);
        const encode = spyOn(moduleWire, "encodeOpenCodeMessagesToCk");
        try {
            /** The slots that `walk` has encoded, in order. */
            const encoded = (walk: (sizeOf: (index: number) => unknown) => void) => {
                encode.mockClear();
                walk(openCodeSlotSizes(host));
                return encode.mock.calls.map(([messages]) => host.indexOf(messages[0]));
            };
            const slots = (count: number) => Array.from({ length: count }, (_, index) => index);
            const walkTo = (end: number) => (sizeOf: (index: number) => unknown) => {
                for (const index of slots(end)) sizeOf(index);
            };
            expect(encoded(walkTo(99))).toEqual(slots(99));
            expect(encoded(walkTo(100))).toEqual(slots(100));
            // A run of slots is inspected together, and a large file behind the end of a window stands in it too.
            expect(encoded(walkTo(33))).toEqual(slots(33));
            expect(encoded((sizeOf) => sizeOf(90))).toEqual([90]);
            const twice = (sizeOf: (index: number) => unknown) => {
                walkTo(5)(sizeOf);
                walkTo(7)(sizeOf);
            };
            expect(encoded(twice)).toEqual(slots(7));
        } finally {
            encode.mockRestore();
        }
    });

    it("leaves a refused slot unsized and sizes every other slot of its run", () => {
        const host = mixedHost(80);
        Object.defineProperty(host[60], "parts", { get: () => [], enumerable: true });
        host[50] = new Proxy({ parts: [] }, {});
        const sizeOf = openCodeSlotSizes(host);
        for (const index of host.keys()) {
            const alone = sizeAlone(host, index);
            expect({ index, size: sizeOf(index) }).toEqual({ index, size: alone });
            expect(alone === undefined).toBe(index === 60 || index === 50);
        }
    });

    it.each([
        ["three-byte text", [{ id: "p1", type: "text", text: "\u6f22".repeat(100_000) }]],
        ["an ignored text part", [{ id: "p1", type: "text", text: "queued", ignored: true }]],
        [
            "a mix of ignored and kept text",
            [
                { id: "p1", type: "text", text: "kept \u20ac" },
                { id: "p2", type: "text", text: "\u4e2d".repeat(5_000), ignored: true },
            ],
        ],
        [
            "a reasoning part whose metadata signature is three-byte text",
            [
                {
                    id: "p1",
                    type: "reasoning",
                    text: "thinking",
                    metadata: { signature: "\u6f22".repeat(4_000) },
                },
            ],
        ],
        [
            "a redacted reasoning part whose metadata carries four-byte data",
            [
                {
                    id: "p1",
                    type: "reasoning",
                    text: "",
                    metadata: { redacted: "\u{1f600}".repeat(2_000) },
                },
            ],
        ],
    ])("bounds the encoded CK of %s", (_, parts) => {
        const message = { info: { id: "msg_1", role: "assistant", sessionID: "ses" }, parts };
        const size = openCodeSlotSizes([message])(0);
        const [encoded] = encodeOpenCodeMessagesToCk([message]);
        const blocks = (encoded?.ck.content ?? []) as unknown[];
        expect(size?.blocks).toBe(blocks.length);
        const utf8 = blocks.reduce<number>(
            (sum, block) => sum + Buffer.byteLength(JSON.stringify(block)),
            0,
        );
        expect(size?.bytes ?? 0).toBeGreaterThanOrEqual(utf8);
    });
});
