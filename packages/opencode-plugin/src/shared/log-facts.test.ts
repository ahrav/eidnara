import { describe, expect, it } from "bun:test";
import { CONNECTION_BACKOFF_CODE } from "../hooks/context/module-transport";
import { plain } from "../testing/plain";
import { HostCallError } from "./host-client/errors";
import {
    checkedFields,
    errorFields,
    type FactFields,
    LOG_FACTS,
    type LogFactKind,
    readFact,
} from "./log-facts";

const TIME = "2026-12-25T14:02:07.123Z";
const written = (kind: string, fields: unknown, tag = "") =>
    `[${TIME}] ${tag}fact ${kind} ${JSON.stringify(fields)}`;

describe("checkedFields", () => {
    it("keeps numbers, switches and members of a list, and no text beside them", () => {
        expect(
            checkedFields("pass", {
                decision: "SOFT+",
                declined: "from /home/acme",
                applied: true,
                elapsed_ms: 12.6,
                messages: "12",
                daemon_ms: Number.NaN,
                summary_begun: "yes",
                acme: "acme",
            }),
        ).toEqual({ decision: "SOFT+", declined: "other", applied: true, elapsed_ms: 13 });
    });

    it("has no list that takes a text of the user's: each member is a plain word", () => {
        for (const fields of Object.values(LOG_FACTS))
            for (const field of Object.values(fields))
                if (Array.isArray(field))
                    for (const member of field) expect(member).toMatch(/^[A-Za-z0-9_+]+$/);
    });
});

describe("errorFields", () => {
    it("reads the class and the codes along the causes, and no message", () => {
        const refused = Object.assign(new Error("connect /home/acme"), { code: "ECONNREFUSED" });
        const cases: [unknown, FactFields][] = [
            [
                new HostCallError("not_sent", "acme", "deadline_expired"),
                { class: "HostCallError", code: "deadline_expired", kind: "not_sent" },
            ],
            // A call that left and had no answer in its time: the daemon can have done what it asked. The kind says so in the
            // client's own word; a fact that leaves it out tells the reader a code alone, which names the wait.
            [
                new HostCallError("outcome_unknown", "acme", "request_deadline"),
                { class: "HostCallError", code: "request_deadline", kind: "outcome_unknown" },
            ],
            // Another error's member of that name is none of the list's words.
            [
                Object.assign(new TypeError("acme"), { kind: "outcome_unknown" }),
                { class: "TypeError" },
            ],
            // The daemon's refusal of a session whose stored state its build does not know is named by its own code.
            [
                new HostCallError("terminal", "acme", "session_state_unsupported"),
                { class: "HostCallError", code: "session_state_unsupported", kind: "terminal" },
            ],
            [
                new TypeError("acme", { cause: refused }),
                { class: "TypeError", code: "ECONNREFUSED" },
            ],
            // The daemon is gone: the dial that nothing took up, as the native addon throws it, and each call inside the
            // pause behind it. A list without these two tells both as "other", and a report then names no cause.
            [
                Object.assign(new Error("shared-memory setup failed"), { code: "GenericFailure" }),
                { class: "Error", code: "GenericFailure" },
            ],
            [
                Object.assign(new Error("acme"), { code: CONNECTION_BACKOFF_CODE }),
                { class: "Error", code: "EIDNARA_HOST_CONNECTION_BACKOFF" },
            ],
            [
                Object.assign(new Error("acme"), { code: "acme_code", status: 413 }),
                { class: "Error", code: "other", http_status: 413 },
            ],
            [
                Object.assign(new Error("acme"), { code: "ERR_SQLITE_ERROR", errcode: 5 }),
                { class: "Error", code: "ERR_SQLITE_ERROR", sqlite_code: 5 },
            ],
            [
                Object.assign(new Error("acme"), {
                    name: "SQLiteError",
                    code: "SQLITE_BUSY",
                    errno: 5,
                }),
                { class: "SQLiteError", code: "SQLITE_BUSY", sqlite_code: 5 },
            ],
            [
                Object.assign(new Error("acme", { cause: { statusCode: 429 } }), { status: 7 }),
                { class: "Error", http_status: 429 },
            ],
            [Object.assign(new Error("acme"), { name: "AcmeError" }), { class: "other" }],
            ["acme", {}],
            [undefined, {}],
        ];
        for (const [error, expected] of cases)
            expect(checkedFields("error", errorFields(error))).toEqual(expected);
        // Each member of these throws where it is read, and what can be read is told all the same.
        const throwing = (...names: string[]) =>
            Object.defineProperties(
                Object.assign(new TypeError("acme"), { code: "EPIPE", status: 500 }),
                Object.fromEntries(
                    names.map((name) => [
                        name,
                        {
                            get: () => {
                                throw new Error("acme");
                            },
                        },
                    ]),
                ),
            );
        for (const [names, expected] of [
            [["cause"], { class: "TypeError", code: "EPIPE", http_status: 500 }],
            [["name", "status"], { code: "EPIPE" }],
            [["name", "code", "status", "statusCode", "errno", "errcode", "cause"], {}],
        ] as const)
            expect(checkedFields("error", errorFields(throwing(...names)))).toEqual(expected);
        const behind = { cause: throwing("name", "cause") };
        expect(checkedFields("error", errorFields(behind))).toEqual({
            code: "EPIPE",
            http_status: 500,
        });
        const revoked = Proxy.revocable({}, {});
        revoked.revoke();
        expect(checkedFields("error", errorFields(revoked.proxy))).toEqual({});
        const endless: { cause?: unknown; name: string } = { name: "Error" };
        endless.cause = endless;
        expect(checkedFields("error", errorFields(endless))).toEqual({ class: "Error" });
    });
});

describe("readFact", () => {
    it("reads what the logger writes, for a session and for the process", () => {
        const fields = { decision: "HARD", applied: true, elapsed_ms: 12 };
        const at = new Date(TIME);
        expect(readFact(written("pass", fields, "[eidnara][ses_1] "))).toEqual({
            at,
            session: "ses_1",
            kind: "pass",
            fields,
        });
        for (const tag of ["", "[eidnara][global] "])
            expect(readFact(written("pass", fields, tag))).toEqual({
                at,
                session: undefined,
                kind: "pass",
                fields,
            });
    });

    it("checks each field again, since anything can write into the file", () => {
        const forged = { decision: "acme", served_from: ["acme"], elapsed_ms: 7, acme: "acme" };
        expect(readFact(written("pass", forged))?.fields).toEqual({
            decision: "other",
            elapsed_ms: 7,
        });
    });

    it("leaves a number out that its field cannot have, and keeps one at each end of the range", () => {
        const cases: [LogFactKind, string, number[], number[]][] = [
            ["error", "http_status", [100, 599], [99, 600, 499.6, -413, 4_111_111_111_111_111]],
            ["capture", "http_status", [413], [41_300]],
            ["error", "sqlite_code", [0, 5, 6922], [-1, 65_536]],
            ["overflow", "reported_limit", [1024, 10_000_000], [1023, 10_000_001]],
            ["pass", "elapsed_ms", [0, 86_400_000], [-1, 86_400_001, 4_111_111_111_111_111]],
            ["pass", "messages", [0, 10_000_000], [0.5, 10_000_001]],
            ["configuration", "warnings", [0, 3], [-3, 4_111_111_111_111_111]],
        ];
        for (const [kind, name, taken, refused] of cases) {
            for (const value of taken)
                expect(readFact(written(kind, { [name]: value }))?.fields).toEqual({
                    [name]: value,
                });
            for (const value of refused)
                expect(readFact(written(kind, { [name]: value }))?.fields, `${value}`).toEqual({});
        }
    });

    it("takes no other line for a fact", () => {
        const turn = written("pass", { applied: true });
        for (const line of plain([
            "",
            turn.slice(1),
            turn.replace("fact pass", "fact acme"),
            turn.replace("fact pass", "fact constructor"),
            turn.replace("fact pass", "[eidnara] a fact pass"),
            turn.replace(TIME, "2026-13-45T99:99:99.999Z"),
            `${turn} and more`,
            written("pass", ["applied"]),
            turn.replace("}", ""),
            `[${TIME}] rust pass¦: decision=HARD applied=true`,
        ]))
            expect(readFact(line), line).toBeUndefined();
    });

    it("knows every kind of the table", () => {
        for (const kind of Object.keys(LOG_FACTS) as LogFactKind[])
            expect(readFact(written(kind, {}))?.kind).toBe(kind);
    });
});
