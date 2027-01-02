import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import * as events from "../hooks/context/event-handler";
import {
    NO_HISTORY_ELSEWHERE_NOTICE,
    noHistoryNotice,
} from "../hooks/context/opencode-transform-adapter";
import { SUMMARY_WAIT_NOTICES } from "../hooks/context/request-ahead";
import * as passes from "../hooks/context/transform-session-client";
import { createRouteNotices } from "./credential-notice";
import { _resetHarnessForTesting, type HarnessId, setHarness } from "./harness";
import * as starts from "./host-lifecycle/start-notice";
import * as capture from "./memory-capture";
import { OTHER_LIBRARY, OTHER_THAN_FIRST, UNSTATED_ADDRESS } from "./moved-address";
import { networkNotice } from "./network-report";
import { fitNotice, MAX_NOTICE_WORDS, wholeNotice, wordsIn } from "./notice-limit";
import {
    KEEPS_FAILING_ELSEWHERE_NOTICE,
    KEEPS_FAILING_NOTICE,
    refusedModelNotices,
} from "./summarizer-failure";
import { summarizerOffNotice } from "./summarizer-off-notice";

const REST = "Eidnara's log has the rest.";
const HARNESSES: HarnessId[] = ["opencode", "pi"];
const LONG = { text: Array(65).fill("cause").join(" "), rank: 0 };

/** No text may be longer, and one that was cut says so. */
const expectShown = (name: string, shown: string | undefined): void =>
    expect([name, shown, wordsIn(shown ?? "") <= MAX_NOTICE_WORDS]).toEqual([name, shown, true]);

beforeEach(_resetHarnessForTesting);
afterEach(_resetHarnessForTesting);

describe("a notice that is too long", () => {
    test("loses what has the highest rank, keeps its order, and says where the rest stands", () => {
        const parts = [
            { text: "last to go", rank: 1 },
            { text: "first to go because it has the highest rank", rank: 5 },
            LONG,
            { text: "short", rank: 3 },
        ];
        expect(fitNotice(parts)).toBe(`last to go ${LONG.text} short ${REST}`);
        const [, , ...fits] = parts;
        expect(fitNotice(fits)).toBe(wholeNotice(fits));
        expect(wordsIn(fitNotice(parts))).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
    });

    test("shows none that stands behind one which found no room", () => {
        const gateway = { text: Array(8).fill("gateway").join(" "), rank: 1 };
        const beside = { text: "beside it", rank: 1 };
        const past = { text: "past it", rank: 2 };
        expect(fitNotice([LONG, gateway, past, beside])).toBe(`${LONG.text} beside it ${REST}`);
        expect(fitNotice([LONG, past, beside])).toBe(`${LONG.text} past it beside it`);
    });

    test("counts one that stands in it twice for two", () => {
        const twice = { text: Array(40).fill("again").join(" "), rank: 1 };
        expect(fitNotice([twice, twice])).toBe(`${twice.text} ${REST}`);
    });
});

type Case<Axes extends Record<string, readonly unknown[]>> = {
    [Name in keyof Axes]: Axes[Name][number];
};

/** Every choice of one value from each of `axes`. */
function casesOf<const Axes extends Record<string, readonly unknown[]>>(axes: Axes): Case<Axes>[] {
    const none: Record<string, unknown>[] = [{}];
    // SAFETY: each step gives every case one more member, a value of the axis with that name.
    return Object.entries(axes).reduce(
        (cases, [name, values]) =>
            cases.flatMap((one) => values.map((value) => ({ ...one, [name]: value }))),
        none,
    ) as Case<Axes>[];
}

/** What can stand between a session and the daemon, alone and beside a daemon that has no copy of the harness. */
const ROUTES = casesOf({
    isNamed: [false, true],
    provider: ["anthropic", "amazon-bedrock"],
    second: [undefined, "openai"],
    difference: [undefined, "differs", "absent_on_host", "absent_on_route"],
    address: [undefined, "https://gateway.example", OTHER_LIBRARY, "region us-west-2"],
    // The daemon's word on what the session stated of its address.
    stated: [undefined, UNSTATED_ADDRESS, OTHER_THAN_FIRST],
    // Whether neither side has a key where the credentials do not differ.
    isKeyless: [true, false],
    harnessUnavailable: [undefined, "descriptor_absent"],
    leftOut: [
        undefined,
        "harness_copy_unwritable",
        "harness_credentials_differ",
        "harness_inputs_differ",
    ],
    // What the settings name the first model for, and what of it is on.
    summarizes: [true, false],
    reviews: [true, false],
    captures: [true, false],
    compacts: [true, false],
}).filter(
    // One that nothing reads makes the same text again.
    ({ difference, isKeyless, harnessUnavailable, leftOut, isNamed }) =>
        (isKeyless || difference === undefined) &&
        (leftOut === undefined || (harnessUnavailable !== undefined && !isNamed)),
);

/** What a route's notice says for the log, and what it shows, one text behind another. */
function told(route: (typeof ROUTES)[number]): { whole: string | undefined; shown: string[] } {
    const { provider, second, difference, address, stated, harnessUnavailable } = route;
    const providers = second === undefined ? [provider] : [provider, second];
    const notices = createRouteNotices(
        () => ({ reason: "the installed release is not 1.11.0" }),
        () => route.leftOut,
        new Set(),
    );
    const [model, ...fallback_models] = providers.map((name) => `${name}/m`);
    const whole = notices.answered(
        {
            ...(route.summarizes ? { history_summarizer: { model, fallback_models } } : {}),
            ...(route.reviews ? { memory_reviewer: { enabled: true, model } } : {}),
            memory: { auto_capture: route.captures },
            compaction: { enabled: route.compacts },
            ...(route.isNamed ? { host: { connection_file: "/run/eidnara.json" } } : {}),
        },
        {
            ...(harnessUnavailable === undefined ? {} : { harnessUnavailable }),
            ...(stated === undefined ? {} : { addressDifferences: { [provider]: stated } }),
            ...(difference === undefined
                ? { credentialDifferences: {}, keyless: route.isKeyless ? [provider] : [] }
                : {
                      credentialDifferences: Object.fromEntries(
                          providers.map((name) => [name, difference]),
                      ),
                  }),
        },
        Uint8Array.of(1),
        address === undefined ? {} : { [provider]: address },
    );
    const shown: string[] = [];
    while (notices.deliver((text) => shown.push(text) > 0));
    return { whole, shown };
}

const KEY = / also (?:need|goes by) |\. Set the daemon's /;

/** How a sentence begins that says what to do against one of these. */
const STEP =
    /`eidnara setup|Install it|Check space|Set the same|run `eidnara daemon stop`|Take `host\.connection_file` out|restart it where it was started|(?:re)?start the daemon that your|Start again from|Set AWS_REGION to|Start Pi with|Name only models of other providers/i;

const TWO_STARTS = /Then start again\. (?!Or ).*start again\.|daemon stop`\. .*daemon stop`/;
const COMPACT = expect.stringContaining("type /compact");

describe.each(HARNESSES)("every notice that comes by itself in %s", (harness) => {
    beforeEach(() => setHarness(harness));

    test("about what the daemon does not do for a session has the first step in it, and the log has all", () => {
        const names: string[] = [];
        for (const route of ROUTES) {
            // Pi names an address or none.
            if (harness === "pi" && route.address === OTHER_LIBRARY) continue;
            const { whole, shown } = told(route);
            if (whole === undefined) continue;
            const name = JSON.stringify(route);
            names.push(name);
            for (const text of shown) {
                expectShown(name, text);
                expect([name, text]).toEqual([name, expect.stringMatching(STEP)]);
                // Two causes can end in the same start, and it is one.
                expect([name, TWO_STARTS.exec(text)?.[0]]).toEqual([name, undefined]);
                // Where nothing compacts the session, the text says what does.
                if (text.includes("is not compacted"))
                    expect([name, text]).toEqual([name, COMPACT]);
            }
            // Whoever sits behind a gateway did not choose it, and this way alone keeps the summaries.
            const isGateway = whole.includes("AWS_ENDPOINT_URL_BEDROCK_RUNTIME");
            expect([name, isGateway]).toEqual([name, shown.join().includes("BEDROCK_RUNTIME")]);
            const isCut = shown.length > 1 || shown.some((text) => text.endsWith(REST));
            expect([name, isCut]).toEqual([name, shown.join() !== whole]);
            expect(whole).not.toContain(REST);
            // What the calls lack beside a copy of the harness is mended ahead of the same start.
            expect([name, KEY.test(shown.join())]).toEqual([name, KEY.test(whole)]);
        }
        expect(names.length).toBeGreaterThan(500);
    });

    test("is short enough", () => {
        const disabled = { model: "anthropic/m", disable: true };
        const reviewer = { enabled: true, model: "google/r" };
        const days = { firstAtMs: Date.UTC(2026, 10, 24), lastAtMs: Date.UTC(2026, 11, 28) };
        const all = { count: 9, unopened: 2, elsewhere: 3, ...days };
        const off = { history_summarizer: { disable: true } };
        const ids = [`mem_${"0".repeat(32)}`];
        const corrected = capture.correctionNotice({
            replaced: ids,
            not_replaced: ids,
            replaced_starts: { [ids[0]]: "Name every log file with the prefix lg55." },
            replaced_by_starts: { [ids[0]]: "Name every log file with the prefix lg66." },
        });
        expect(corrected.notice).toMatch(/lg55.*lg66/s);
        const beside = capture.correctionNotice({
            stands_beside: ids,
            stands_beside_starts: { [ids[0]]: "Name every log file with the prefix lg55." },
        });
        const forAll = capture.correctionNotice({
            stands_for_all: ids,
            stands_for_all_starts: { [ids[0]]: "Name every log file with the prefix lg55." },
        });
        // Words that find no room go from the end on, and no id does.
        const two = ["1", "2"].map((digit) => `mem_${digit.repeat(32)}`);
        const spelled = two.map((id, at) => [id, `${"ab"[at]} `.repeat(40).trim()]);
        const wordy = capture.correctionNotice({
            replaced: two,
            replaced_starts: Object.fromEntries(spelled),
        });
        expect(wordy.notice).toContain(`${two[0]}\n  "a a `);
        expect(wordy.notice).toContain(`\n${two[1]}\nTo have a rule back`);
        const texts: Record<string, string | undefined> = {
            ...Object.fromEntries(
                [
                    {},
                    { memory: { auto_capture: false } },
                    { compaction: { enabled: false } },
                    { memory_reviewer: reviewer },
                    { memory_reviewer: { enabled: true } },
                    { memory_reviewer: reviewer, history_summarizer: { disable: true } },
                ].map((config) => [
                    `off ${JSON.stringify(config)}`,
                    summarizerOffNotice({ history_summarizer: disabled, ...config })?.shown,
                ]),
            ),
            "a correction of many words": wordy.notice,
            given: capture.givenUpToast({ count: 3, ...days }),
            unopened: capture.givenUpToast({ count: 3, unopened: 3, ...days }),
            elsewhere: capture.givenUpToast({ count: 3, unopened: 1, elsewhere: 2, ...days }),
            "all three": capture.givenUpToast(all),
            "without a model": capture.givenUpToast(all, off),
            "keeps failing": KEEPS_FAILING_NOTICE,
            "keeps failing elsewhere": KEEPS_FAILING_ELSEWHERE_NOTICE,
            repeat: capture.rejectedRepeatNotice([`mem_${"0".repeat(32)}`]),
            "a repeat that quotes 40 words": capture.rejectedRepeatNotice(
                ["mem_0"],
                new Map([["mem_0", "a ".repeat(40)]]),
            ),
            foreign: capture.foreignSessionNotice(),
            corrected: corrected.notice,
            "a correction beside the rule": beside.notice,
            "a correction beside the project's rule": forAll.notice,
            "corrected elsewhere": corrected.elsewhere,
            "came on": capture.captureCameOnNotice(undefined),
            "came on at a named daemon": capture.captureCameOnNotice("/run/eidnara.json"),
            "no history": noHistoryNotice("a prompt of mine ".repeat(40)),
            "no history elsewhere": NO_HISTORY_ELSEWHERE_NOTICE,
            "a new store": starts.newStoreNotice("/srv/eidnara/context"),
            "a new store below a name that is escaped": starts.newStoreNotice(
                "/srv/\u001b/eidnara/context",
            ),
        };
        for (const { refusedFor, servedLastApplied } of casesOf({
            refusedFor: ["half", "form", "large", "changed", "failed", "unwritten"],
            servedLastApplied: [false, true],
        }))
            texts[`refused for ${refusedFor}, ${servedLastApplied}`] = passes.refusedNotice(
                {
                    kind: "declined",
                    refusedFor,
                    servedLastApplied,
                    ...(servedLastApplied ? { hasMemoryBlock: true as const } : {}),
                },
                harness,
            );
        for (const [name, value] of [
            ...Object.entries(events),
            ...Object.entries(passes),
            ...Object.entries(starts),
            ...Object.entries(capture),
            ...Object.entries(SUMMARY_WAIT_NOTICES),
            ...Object.entries(starts.KERNEL_NOTICES),
        ])
            if (
                typeof value === "string" &&
                (/NOTICE$/.test(name) ||
                    name in SUMMARY_WAIT_NOTICES ||
                    name in starts.KERNEL_NOTICES)
            )
                texts[name] = value;
        for (const names of [
            ["HTTPS_PROXY"],
            ["NODE_EXTRA_CA_CERTS"],
            ["HTTPS_PROXY", "NODE_EXTRA_CA_CERTS"],
        ]) {
            const here = Object.fromEntries(names.map((name) => [name, "set"]));
            const lacks = { network: { taken: [], left_out: {} } };
            texts[`network ${names}`] = networkNotice(lacks, here, harness);
            texts[`network beyond ${names}`] = networkNotice(
                { network: { taken: names, left_out: {} } },
                {},
                harness,
            );
        }
        for (const model of [undefined, "anthropic/m"])
            for (const config of [{}, off]) {
                const name = `unread ${JSON.stringify({ model, config })}`;
                capture.noticeUnreadText(
                    { oldestAtMs: 0, config, ...(model ? { model } : {}) },
                    (text) => {
                        texts[name] = text;
                        return false;
                    },
                );
                expect(texts[name]).toBeDefined();
            }
        for (const name of ["without a model", `unread ${JSON.stringify({ config: off })}`])
            expect(texts[name]).toContain("history_summarizer.disable is true");
        const refusals = starts.createStartRefusalAnnouncer(() => ({}));
        let refusal = "";
        refusals.listen((text) => {
            texts[refusal] = text;
        });
        for (const [reason, remediation, state] of [
            ["native_payload_invalid", "reinstall_eidnara", "running"],
            ["incompatible_daemon", "align_versions", "stopped"],
            ["harness_unavailable", "restart_with_supported_harness", "unavailable"],
            ["unsupported_install_layout", null, "unavailable"],
        ] as const) {
            refusal = `start ${reason}`;
            refusals.refused(reason, remediation, undefined, state);
            expect(texts[refusal]).toBeDefined();
        }
        for (const { text } of refusedModelNotices({
            models: [{ named: "openai/gpt", taken: "openai/gpt-mini" }],
            summarizerStopped: true,
        }))
            texts["another model"] = text;
        for (const [name, text] of Object.entries(texts)) expectShown(name, text);
        expect(Object.values(texts).filter(Boolean).length).toBeGreaterThan(40);
    });

    test("about a settings file that nobody can read is short enough", async () => {
        for (const config of [
            {
                memory: {},
                history_summarizer: { model: "a/b" },
                memory_reviewer: { enabled: true, model: "a/b" },
            },
            { host: { connection_file: "/run/eidnara.json" } },
        ]) {
            const told: string[] = [];
            const client = capture.tellingOfTheSwitch(
                { call: async () => ({ state: "ready", unread: true }) } as never,
                config,
                (notice) => told.push(notice()) > 0,
            );
            await client.call({ sessionId: "ses", projectRoot: "/repo" } as never);
            expect(told).toHaveLength(1);
            for (const text of told) expectShown(JSON.stringify(config), text);
        }
    });
});
