/**
 * A `get` of `eidnara_memory` one of whose answers comes over a route of another person or another project than the
 * session has when the call ends. The tests of both wrappers run each case.
 */

import type { FakeKernelTransport } from "../shared/kernel-client-testing/fake-kernel";
import { ALICE } from "./named-person";

interface Tool {
    transport: FakeKernelTransport;
    get: (objectIds: string[]) => Promise<string>;
}

const BOB = { person: { ...ALICE, name: "bob" } };
const NOBODY = { person: undefined };
const ELSEWHERE = { resolvedRoot: "/another/project" };
const ANSWERS = [
    "the first read",
    "the read that is sent again",
    "the lookup of a newer version",
    "the read of that version",
    "the question for the marks",
];

const id = (letter: string) => `mem_${letter.repeat(32)}`;
const TEXT = "Kept for alice.";

/** What the tool gives where answer `at` comes over the route of `other`, which the session has from then on where `lasts` says so. The connection changes behind the first answer, so each of the five requests is sent. */
async function got({ transport, get }: Tool, at: number, other: object, lasts: boolean) {
    const row = { decision_kind: "ARCHITECTURE", summary: TEXT };
    transport.kernel.seedDecision({ ...row, object_id: id("a") });
    transport.kernel.seedCorrection(id("a"), { ...row, object_id: id("b") });
    transport.kernel.seedDecision({ ...row, object_id: id("c") });
    const hers = { person: ALICE, resolvedRoot: undefined };
    Object.assign(transport, hers, {
        connectionIdentity: () => String(transport.calls.length > 0),
    });
    const send = transport.call.bind(transport);
    transport.call = async (args) => {
        const isOther = transport.calls.length + 1 === at;
        if (isOther) Object.assign(transport, other);
        const answer = await send(args);
        if (isOther && !lasts) Object.assign(transport, hers);
        return answer;
    };
    const text = await get([id("c"), id("a")]);
    return { text, sent: transport.calls.length };
}

const DIVERGED =
    "Error: Memory is unavailable because the known snapshot is ahead of the store; cached tokens were dropped.";

/** The name of each case, and what it got and should get. */
export const OTHER_ROUTES: [string, (tool: Tool) => Promise<[object, object]>][] = [
    ...(
        [
            ["another person", BOB],
            ["nobody", NOBODY],
            ["another project", ELSEWHERE],
        ] as const
    ).flatMap(([whose, other]) =>
        ANSWERS.flatMap((answer, at) =>
            // From the first answer on, that route is the session's own.
            (at === 0 ? [false] : [false, true]).map((lasts): (typeof OTHER_ROUTES)[number] => [
                `gives no memory where ${answer} was answered for ${whose}, ${lasts ? "as the session is from then on" : "and the next one as before"}`,
                async (tool) => [
                    { text: (await got(tool, at + 1, other, lasts)).text },
                    { text: DIVERGED },
                ],
            ]),
        ),
    ),
    [
        "gives the memories where each of the five answers is the session's own",
        async (tool) => {
            const { text, sent } = await got(tool, 0, {}, false);
            return [
                { texts: text.split(TEXT).length - 1, sent },
                { texts: 2, sent: ANSWERS.length },
            ];
        },
    ],
];
