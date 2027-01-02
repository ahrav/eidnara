/** What Pi's totals lack of a session's summaries, by the daemon's rows and the usage entries that the session holds. */
import { expect, it } from "bun:test";
import type { Api, Model } from "@earendil-works/pi-ai";
import { unbookedSummaries } from "./summary-usage";

const SINCE = Date.UTC(2027, 0, 1, 15, 12, 52, 564);
const NOTE = "session ses-1, counted since 2027-01-01T15:12:52.564Z";
// USD a million tokens, and twice that for a request of more than 200,000 input tokens.
const base = { input: 3, output: 15, cacheRead: 0.3, cacheWrite: 3.75 };
const tiers = [
    { inputTokensAbove: 200_000, input: 6, output: 30, cacheRead: 0.6, cacheWrite: 7.5 },
];
const opus = { provider: "anthropic", id: "opus", cost: { ...base, tiers } } as Model<Api>;
const listed = (name: string) => (name === "anthropic/opus" ? opus : undefined);

type Counts = [input: number, output: number, cacheRead: number, cacheWrite: number];
const row = (model: string | undefined, calls: number, counts: Counts, more: object = {}) => {
    const [input, output, cache_read, cache_write] = counts;
    const tokens = { input, output, cache_read, cache_write };
    return { kind: "summary", model, calls, unreported: 0, refused: 0, ...tokens, ...more };
};
/** A usage entry as Pi stores it, with the counts and the total cost alone. */
const entry = (model: string, [input, output, cacheRead, cacheWrite]: Counts, note = NOTE) => {
    const [provider, id] = model.split("/");
    const usage = { input, output, cacheRead, cacheWrite };
    return { type: "usage", kind: "eidnara_summary", provider, model: id, note, usage };
};
/** What is added for `session`'s rows beside `held`: each record's model, note, four counts and total cost. */
function added(session: unknown[], held: unknown[] = [], more: object = {}, id = "ses-1") {
    const usage = { since_ms: SINCE, session, ...more };
    return unbookedSummaries(usage, id, held, listed).map((record) => {
        const { input, output, cacheRead, cacheWrite, totalTokens, cost } = record.usage;
        expect(record.kind).toBe("eidnara_summary");
        expect(totalTokens).toBe(input + output + cacheRead + cacheWrite);
        expect(cost.input + cost.output + cost.cacheRead + cost.cacheWrite).toBeCloseTo(cost.total);
        const counts = [input, output, cacheRead, cacheWrite];
        return [`${record.provider}/${record.model}`, record.note, counts, +cost.total.toFixed(9)];
    });
}

// Rejects a price for a model that Pi does not list, an entry for the project's rows, a provider that Pi's name for the
// model replaced, a note without the session or with another form of the time, a name that is cut at another `/` than
// its first, and a model without usable rates that spoils the cost or holds up the rows beside it.
it("adds two summaries by two models with their counts, and the price where Pi lists the model", () => {
    const project = ["sorting", "review", "extraction"].map((kind) => ({
        ...row(undefined, 3, [9, 9, 9, 9]),
        kind,
    }));
    const session = [
        row("anthropic/opus", 1, [100_000, 2_000, 40_000, 10_000]),
        row("openai/gpt", 1, [5_000, 300, 0, 0]),
    ];
    // 0.3 + 0.03 + 0.012 + 0.0375 USD, and nothing for the model without a price.
    expect(added(session, [], { project })).toEqual([
        ["anthropic/opus", NOTE, [100_000, 2_000, 40_000, 10_000], 0.3795],
        ["openai/gpt", NOTE, [5_000, 300, 0, 0], 0],
    ]);
    // Pi lists the model under its Codex login, and the entry keeps the daemon's name: with the login gone the row
    // still finds its entry.
    const codex = (name: string) => ({ ...opus, provider: "openai-codex", id: name.slice(7) });
    const status = { since_ms: SINCE, session: [session[1]] };
    const [first] = unbookedSummaries(status, "ses-1", [], codex);
    expect([first?.provider, first?.model, first?.usage.cost.total.toFixed(9)]).toEqual([
        "openai",
        "gpt",
        "0.019500000",
    ]);
    expect(unbookedSummaries(status, "ses-1", [{ type: "usage", ...first }], listed)).toEqual([]);
    const nested = {
        since_ms: SINCE,
        session: [row("openrouter/anthropic/opus", 1, [10, 5, 0, 0])],
    };
    const [deep] = unbookedSummaries(nested, "ses-1", [], listed);
    expect([deep?.provider, deep?.model]).toEqual(["openrouter", "anthropic/opus"]);
    expect(unbookedSummaries(nested, "ses-1", [{ type: "usage", ...deep }], listed)).toEqual([]);
    // An extension can list a model with no rates, with one that is no number, or with rates below zero.
    const below = { input: -3, output: -15, cacheRead: 0, cacheWrite: 0 };
    for (const cost of [undefined, { ...base, input: Number.NaN }, below]) {
        const odd = (name: string) =>
            name === "openai/gpt" ? ({ ...opus, cost } as Model<Api>) : listed(name);
        const records = unbookedSummaries({ since_ms: SINCE, session }, "ses-1", [], odd);
        expect(records.map((record) => +record.usage.cost.total.toFixed(9))).toEqual([0.3795, 0]);
    }
});

// Rejects a second entry for a row that stands as it was, the whole row where it grew, a count below zero where the file
// holds more than the row in one count, and a sum that leaves out one of two entries.
it("adds only what a row has above the entries of its kind, note, provider and model, in each count", () => {
    const first = entry("anthropic/opus", [100_000, 2_000, 40_000, 10_000]);
    const same = [row("anthropic/opus", 1, [100_000, 2_000, 40_000, 10_000])];
    expect(added(same, [first])).toEqual([]);
    const grown = [row("anthropic/opus", 2, [130_000, 2_500, 40_000, 10_000])];
    // 30,000 and 500 more: 0.09 + 0.0075 USD.
    expect(added(grown, [first])).toEqual([["anthropic/opus", NOTE, [30_000, 500, 0, 0], 0.0975]]);
    const second = entry("anthropic/opus", [30_000, 500, 0, 0]);
    expect(added(grown, [first, second])).toEqual([]);
    expect(added(grown, [first, second, second])).toEqual([]);
    expect(added(grown, [entry("anthropic/opus", [200_000, 100, 0, 0])])).toEqual([
        ["anthropic/opus", NOTE, [0, 2_400, 40_000, 10_000], 0.0855],
    ]);
    // Entries of another kind, model, provider or type stand for nothing of the row.
    const others = [
        { ...first, kind: "eidnara_extraction" },
        { ...first, model: "sonnet" },
        { ...first, provider: "openai" },
        { ...first, type: "custom" },
    ];
    expect(added(same, [...others, null, "x"])).toHaveLength(1);
});

// Rejects a note that names the daemon's start for a count that began anew, which leaves the new row out, and a fork or
// a daemon that started again that finds the entries of before.
it("takes a count that began anew, a daemon that started again and a fork for counts of their own", () => {
    const before = entry("anthropic/opus", [100_000, 2_000, 40_000, 10_000]);
    const anew = row("anthropic/opus", 1, [40_000, 900, 0, 0], { since_ms: SINCE + 60_000 });
    const later = "session ses-1, counted since 2027-01-01T15:13:52.564Z";
    const whole = ["anthropic/opus", later, [40_000, 900, 0, 0], 0.1335];
    expect(added([anew], [before])).toEqual([whole]);
    const restarted = { since_ms: SINCE + 60_000 };
    expect(added([{ ...anew, since_ms: undefined }], [before], restarted)).toEqual([whole]);
    expect(added([anew], [before, entry("anthropic/opus", [40_000, 900, 0, 0], later)])).toEqual(
        [],
    );
    const forked = added([row("anthropic/opus", 1, [7, 5, 0, 0])], [before], {}, "fork-2");
    expect(forked.map(([, note]) => note)).toEqual([NOTE.replace("ses-1", "fork-2")]);
});

// Rejects the price of one long request for a sum of several, and the base price for one request above the threshold.
it("prices a difference of several calls at the model's base price and one long call at its tier", () => {
    const sum: Counts = [240_000, 1_000, 0, 0];
    // One request of 240,000: 240,000 x 6 + 1,000 x 30. Two of 120,000 each: 240,000 x 3 + 1,000 x 15.
    expect(added([row("anthropic/opus", 1, sum)])).toEqual([["anthropic/opus", NOTE, sum, 1.47]]);
    expect(added([row("anthropic/opus", 2, sum)])).toEqual([["anthropic/opus", NOTE, sum, 0.735]]);
    // The third call alone is behind two that were added one by one, and a call without a report is none.
    const third = row("anthropic/opus", 4, [490_000, 1_000, 0, 0], { unreported: 1 });
    const held = [
        entry("anthropic/opus", [120_000, 500, 0, 0]),
        entry("anthropic/opus", [120_000, 500, 0, 0]),
    ];
    expect(added([third], held)).toEqual([["anthropic/opus", NOTE, [250_000, 0, 0, 0], 1.5]]);
    // With one entry the difference can hold two calls, as can one call behind an entry of two: 370,000 x 3 + 500 x 15.
    expect(added([third], held.slice(0, 1))).toEqual([
        ["anthropic/opus", NOTE, [370_000, 500, 0, 0], 1.1175],
    ]);
});

// Rejects an entry of one project's count that stands for another's whose beginning is a millisecond later. That no two
// counts begin alike is the daemon's rule: `no_two_counts_of_one_session_id_begin_alike` in its `model_usage.rs`.
it("adds the counts of two projects that share the session's id", () => {
    const first = row("anthropic/opus", 1, [1_000, 50, 0, 0], { since_ms: SINCE });
    const second = row("anthropic/opus", 1, [900, 40, 0, 0], { since_ms: SINCE + 1 });
    const held = unbookedSummaries({ since_ms: 1, session: [first] }, "ses-1", [], listed).map(
        (record) => ({ type: "usage", ...record }),
    );
    const counts = ([, , counts]: unknown[]) => counts;
    expect(added([second], held).map(counts)).toEqual([[900, 40, 0, 0]]);
    expect(added([first], held)).toEqual([]);
});

// Rejects the tokens of a ninth model left out, which the build of 2 January 2027 did, and a second entry for them.
it("adds the row whose models the daemon does not name, with its tokens and no cost", () => {
    // A model that is listed under the very name, and that a summary ran under, is another one and has its price.
    const like = "eidnara/unnamed-model";
    const all = (name: string) => (name === like ? opus : listed(name));
    const session = [row(like, 1, [7, 5, 0, 0]), row(undefined, 3, [900, 40, 30, 2])];
    const [named, unnamed] = unbookedSummaries({ since_ms: SINCE, session }, "ses-1", [], all);
    expect([named?.note, named?.usage.cost.total.toFixed(6)]).toEqual([NOTE, "0.000096"]);
    const note = `${NOTE}, models not named`;
    expect(unnamed).toMatchObject({ provider: "eidnara", model: "unnamed-model", note });
    const { cost, ...counts } = unnamed?.usage ?? {};
    const tokens = { input: 900, output: 40, cacheRead: 30, cacheWrite: 2, totalTokens: 972 };
    expect([counts, cost?.total]).toEqual([tokens, 0]);
    const held = [named, unnamed].map((record) => ({ type: "usage", ...record }));
    expect(added(session, held)).toEqual([]);
    const grown = [session[0], row(undefined, 4, [950, 40, 30, 2])];
    expect(added(grown, held)).toEqual([[like, note, [50, 0, 0, 0], 0]]);
});

it("adds nothing for a row without whole counts, without a start or with an odd name, and does not throw", () => {
    const counts: Counts = [10, 5, 0, 0];
    const named = row("anthropic/opus", 1, counts);
    for (const odd of [
        { ...named, model: null },
        row("opus", 1, counts),
        row("/opus", 1, counts),
        { ...named, kind: "sorting" },
        { ...named, input: undefined },
        { ...named, output: -1 },
        { ...named, cache_read: 1.5 },
        { kind: "summary", model: "anthropic/opus", calls: 2, unreported: 2, refused: 0 },
        row("anthropic/opus", 1, [0, 0, 0, 0]),
        null,
        "row",
    ])
        expect(added([odd])).toEqual([]);
    for (const since_ms of [undefined, null, "x", -1, 1.5, 9e15])
        expect(added([named], [], { since_ms })).toEqual([]);
    for (const usage of [
        undefined,
        null,
        "x",
        {},
        { since_ms: SINCE },
        { since_ms: SINCE, session: {} },
    ])
        expect(unbookedSummaries(usage, "ses-1", [], listed)).toEqual([]);
});
