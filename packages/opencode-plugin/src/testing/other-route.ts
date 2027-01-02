/**
 * A `get` of `eidnara_memory` one of whose answers comes over another route than the session had when the call began:
 * of another person, of another project, or over another connection. The tests of both wrappers run each case.
 */

import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { FakeKernelTransport } from "../shared/kernel-client-testing/fake-kernel";
import { ALICE } from "./named-person";

interface Tool {
    transport: FakeKernelTransport;
    /** One `get` in a session of `directory`, or of the test's own directory. */
    get: (objectIds: string[], directory?: string) => Promise<string>;
}

const BOB = { person: { ...ALICE, name: "bob" } };
const SECOND = { connectionIdentity: () => "second" };
const ANSWERS = [
    "the first read",
    "the lookup of a newer version",
    "the read of that version",
    "the question for the marks",
];
const CHANGED =
    "Error: The project of this session's directory or the name that it reads as changed while the call ran, so no memory is given. Send the call again.";

const id = (letter: string) => `mem_${letter.repeat(32)}`;
const TEXT = "Kept for alice.";

/** What the tool gives, and how many requests it sent, where answer `at` comes over the route of `other`, which the session has from then on where `lasts` says so. Behind answer `movesAt` the connection alone changes. */
async function got(
    { transport, get }: Tool,
    at: number,
    other: object,
    lasts: boolean,
    movesAt?: number,
) {
    const row = { decision_kind: "ARCHITECTURE", summary: TEXT };
    transport.kernel.seedDecision({ ...row, object_id: id("a") });
    transport.kernel.seedCorrection(id("a"), { ...row, object_id: id("b") });
    transport.kernel.seedDecision({ ...row, object_id: id("c") });
    let own = { person: ALICE, resolvedRoot: undefined, connectionIdentity: () => "first" };
    Object.assign(transport, own);
    const send = transport.call.bind(transport);
    transport.call = async (args) => {
        const isOther = transport.calls.length + 1 === at;
        if (isOther) Object.assign(transport, other);
        const answer = await send(args);
        const moves = transport.calls.length === movesAt;
        if (moves) own = { ...own, ...SECOND };
        if (moves || (isOther && !lasts)) Object.assign(transport, own);
        return answer;
    };
    const text = await get([id("c"), id("a")]);
    return { text, sent: transport.calls.length };
}

const given = ({ text, sent }: { text: string; sent: number }) => ({
    memories: text.startsWith("Error:") ? text : text.split(TEXT).length - 1,
    sent,
});

type Case = [string, (tool: Tool) => Promise<[object, object]>];

/** The name of each case, and what it got and should get. */
export const OTHER_ROUTES: Case[] = [
    ...(
        [
            ["another person", BOB],
            ["nobody", { person: undefined }],
            ["another project", { resolvedRoot: "/another/project" }],
            ["another person over another connection", { ...BOB, ...SECOND }],
        ] as const
    ).flatMap(([whose, other]) =>
        ANSWERS.flatMap((answer, at) =>
            [false, true].map(
                (lasts): Case => [
                    `gives no memory and sends no more where ${answer} was answered for ${whose}, ${lasts ? "as the session is from then on" : "and the session is its own again"}`,
                    async (tool) => [
                        await got(tool, at + 1, other, lasts),
                        { text: CHANGED, sent: at + 1 },
                    ],
                ],
            ),
        ),
    ),
    ...ANSWERS.map(
        (answer, at): Case => [
            `makes the call once more where the connection alone changed behind ${answer}`,
            async (tool) => [
                given(await got(tool, at + 1, SECOND, true)),
                // Nothing goes out over the new connection ahead of the second look.
                { memories: 2, sent: at + 1 + ANSWERS.length },
            ],
        ],
    ),
    ...ANSWERS.map(
        (answer, at): Case => [
            `gives no memory where the connection changed, and ${answer} of the second look was answered for another person`,
            async (tool) => [
                await got(tool, at + 2, BOB, false, 1),
                { text: CHANGED, sent: at + 2 },
            ],
        ],
    ),
    [
        "gives the memories where each of the four answers is the session's own",
        async (tool) => [
            given(await got(tool, 0, {}, false)),
            { memories: 2, sent: ANSWERS.length },
        ],
    ],
    [
        "gives no memory where the name changed behind the last answer",
        async (tool) => {
            const { transport } = tool;
            const send = transport.call.bind(transport);
            transport.call = async (args) => {
                const answer = await send(args);
                if (transport.calls.length === ANSWERS.length) Object.assign(transport, BOB);
                return answer;
            };
            return [await got(tool, 0, {}, false), { text: CHANGED, sent: ANSWERS.length }];
        },
    ],
    [
        "gives no memory where the session's directory leads to another project at the end",
        async ({ transport, get }) => {
            const base = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-moves-")));
            const directory = join(base, "link");
            const lead = (to: string) => {
                // A checkout of its own, also where the temporary directory lies in one.
                mkdirSync(join(base, to, ".git"), { recursive: true });
                rmSync(directory, { force: true });
                symlinkSync(join(base, to), directory);
            };
            try {
                lead("one");
                const row = { decision_kind: "ARCHITECTURE", summary: TEXT, labeled: false };
                transport.kernel.seedDecision({ ...row, object_id: id("c") });
                const before = await get([id("c")], directory);
                const send = transport.call.bind(transport);
                transport.call = (args) => send(args).finally(() => lead("two"));
                const after = await get([id("c")], directory);
                return [
                    { before: before.includes(TEXT), after },
                    { before: true, after: CHANGED },
                ];
            } finally {
                rmSync(base, { recursive: true });
            }
        },
    ],
];
