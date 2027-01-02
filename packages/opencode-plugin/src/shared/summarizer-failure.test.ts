import { describe, expect, it } from "bun:test";
import { createHash } from "node:crypto";
import causes from "../../../../crates/daemon/assets/summarizer-causes.json";
import shapes from "../../../../crates/daemon/assets/summarizer-failures.json";
import {
    NO_KEY,
    NOT_TOLD,
    OTHER_LIBRARY,
    OTHER_THAN_FIRST,
    UNSTATED_ADDRESS,
} from "./moved-address";
import { RUNNERS } from "./runner-notice";
import {
    isChainRefused,
    parseFailedRuns,
    RUNS,
    refusedModelNotices,
    type SummarizerHost,
    summarizerDoctorText,
    summarizerNotice,
    summaryOutage,
} from "./summarizer-failure";

const failed = (...failures: [model: string, cause: string][]) => ({
    consecutive_publish_failures: 0,
    model_failures: failures.map(([model, cause]) => ({ model, cause })),
});
const text = (host: SummarizerHost, ...failures: [model: string, cause: string][]) =>
    summarizerNotice(failed(...failures), host)?.text;

describe("isChainRefused", () => {
    // Rejects a cause that the next try can pass taken for one that waits for the user, and one such model that is enough.
    it("is so only where each model that was asked failed for a cause that waits for the user", () => {
        const expected = {
            credential_missing: true,
            credential_refused: true,
            aws_login: true,
            aws_credentials: false,
            provider_unsupported: true,
            unavailable: false,
            refused: true,
            harness_unavailable: false,
            too_long: false,
            unusable_answer: false,
            unknown: false,
        };
        expect(Object.keys(expected).sort()).toEqual([...causes].sort());
        const isRefused = (...of: string[]) =>
            isChainRefused({
                history_summarizer: failed(...of.map((cause): [string, string] => ["a/b", cause])),
            });
        for (const [cause, answer] of Object.entries(expected)) {
            expect([cause, isRefused(cause)]).toEqual([cause, answer]);
            expect([cause, isRefused("refused", cause)]).toEqual([cause, answer]);
            expect([cause, isRefused(cause, "refused")]).toEqual([cause, answer]);
        }
        expect(isRefused("a cause of a later daemon")).toBe(false);
        for (const status of [undefined, null, "ok", {}, { history_summarizer: null }])
            expect(isChainRefused(status)).toBe(false);
        expect(isRefused()).toBe(false);
    });
});

describe("summaryOutage", () => {
    it("tells a refused key and a provider with no answer from every other cause", () => {
        const expected = {
            credential_missing: undefined,
            credential_refused: "key_refused",
            aws_login: undefined,
            aws_credentials: undefined,
            provider_unsupported: undefined,
            unavailable: "no_answer",
            refused: undefined,
            harness_unavailable: undefined,
            too_long: undefined,
            unusable_answer: undefined,
            unknown: undefined,
        };
        expect(Object.keys(expected).sort()).toEqual([...causes].sort());
        const outage = (...of: string[]) =>
            summaryOutage({
                history_summarizer: failed(...of.map((cause): [string, string] => ["a/b", cause])),
            });
        for (const [cause, answer] of Object.entries(expected)) {
            expect([cause, outage(cause)]).toEqual([cause, answer]);
            expect([cause, outage("refused", cause)]).toEqual([cause, answer]);
        }
        expect(outage("unavailable", "credential_refused")).toBe("key_refused");
        expect(outage("credential_refused", "unavailable")).toBe("key_refused");
        expect(outage("a cause of a later daemon")).toBeUndefined();
        // A wait that the user's own limit ended is no outage, where no other model had one. A value that is no limit says nothing.
        const limited = (harness_limit_ms: unknown, ...others: object[]) => {
            const ended = { model: "a/b", cause: "unavailable", harness_limit_ms };
            return summaryOutage({ history_summarizer: { model_failures: [ended, ...others] } });
        };
        expect(limited(30000)).toBeUndefined();
        expect(limited(30000, { model: "c/d", cause: "unavailable" })).toBe("no_answer");
        expect([limited(0), limited(600_000), limited("1")]).toEqual(Array(3).fill("no_answer"));
        for (const status of [
            undefined,
            {},
            { history_summarizer: null },
            { history_summarizer: {} },
            failed(["a/b", "unavailable"]),
        ]) {
            expect(summaryOutage(status)).toBeUndefined();
        }
    });
});

describe("summarizerNotice", () => {
    it("says nothing where the daemon reports no failure", () => {
        for (const status of [
            undefined,
            null,
            "failed",
            {},
            { consecutive_publish_failures: 3 },
            { model_failures: "openai/a" },
            { model_failures: [] },
            { model_failures: [null, {}, { model: "openai/a" }, { cause: "refused" }] },
        ]) {
            expect(summarizerNotice(status, "OpenCode")).toBeUndefined();
        }
    });

    it("says that the last try gave way, and what failed before it", () => {
        const gaveWay =
            "The last try to summarize this session gave way to a newer request before it asked a model, so nothing " +
            "failed. The next request can start it again, and after three such tries in a row one goes on.";
        expect(summarizerNotice({ gave_way: true }, "Pi")).toEqual({
            text: gaveWay,
            first: gaveWay,
        });
        for (const gave_way of [false, 1, "true", null]) {
            expect(summarizerNotice({ gave_way }, "Pi")).toBeUndefined();
        }
        const status = failed(["openai/gpt-6", "unavailable"]);
        const alone = summarizerNotice(status, "Pi");
        const both = summarizerNotice({ ...status, gave_way: true }, "Pi");
        const lead = "The last try to summarize this session";
        const said = `${alone?.text} ${gaveWay}`;
        const text = said.replace(`${lead} failed.`, `${lead} that asked a model failed.`);
        expect(both).toEqual({ short: alone?.short, text, first: text });
        expect(both?.short).toStartWith("Last summary failed: ");
    });

    it("names the model, the reason and the step for a key", () => {
        const refused =
            "The last try to summarize this session failed. The call to `openai/gpt-6` was not authorized: the provider " +
            "does not accept the credential, or gives it no access to this model. Give the credential access to the model, " +
            "or put `OPENAI_API_KEY` right, close every harness, run `eidnara daemon stop`, and start again. " +
            "Or choose another model with `eidnara setup`.";
        expect(summarizerNotice(failed(["openai/gpt-6", "credential_refused"]), "Pi")).toEqual({
            short: "Last summary failed: the call to openai/gpt-6 was not authorized",
            text: refused,
            first: refused,
        });
        expect(text("OpenCode", ["anthropic/claude-haiku-4-5", "credential_missing"])).toBe(
            "The last try to summarize this session failed. The daemon could not call `anthropic/claude-haiku-4-5`: it has " +
                "no credential for the provider, or another one than this session, or this session did not call the provider at its own address. " +
                "A login of OpenCode does not serve for summaries. " +
                "Set `ANTHROPIC_API_KEY` in the environment that OpenCode starts from, close every harness, run " +
                "`eidnara daemon stop`, and start again. Or put a model first whose provider the daemon has a key for, " +
                "which then gets the session's text. A later one does not step in.",
        );
    });

    it("leaves out a model that Pi does not have, of which another notice tells", () => {
        const refused = {
            models: [{ named: "openai/gpt-6", taken: "openai/gpt-6.3-astra" }],
            summarizerStopped: false,
        };
        const both = failed(["openai/gpt-6", "refused"], ["anthropic/b", "unavailable"]);
        expect(summarizerNotice(both, "Pi", refused)).toEqual(
            summarizerNotice(failed(["anthropic/b", "unavailable"]), "Pi"),
        );
        expect(summarizerNotice(both, "Pi")?.text).toContain("`openai/gpt-6`");
        expect(
            summarizerNotice(failed(["openai/gpt-6", "refused"]), "Pi", refused),
        ).toBeUndefined();
    });

    it("sends no user of a ChatGPT login to a key that is right", () => {
        const refused = text("Pi", ["openai-codex/gpt-6", "credential_refused"]);
        expect(refused).toBe(
            "The last try to summarize this session failed. Pi calls `openai-codex/gpt-6` on a ChatGPT login, and the " +
                "daemon's calls have no login of yours. Write the model as `openai/...` in eidnara.jsonc to have it called " +
                "with `OPENAI_API_KEY`. Or choose another model with `eidnara setup`.",
        );
        const missing = text("Pi", ["openai-codex/gpt-6", "credential_missing"]);
        expect(missing).toContain(
            "set `OPENAI_API_KEY` in the environment that Pi starts from, close every harness",
        );
        expect(text("Pi", ["openai-codex/gpt-6", "unavailable"])).toContain(
            "gave no answer in time",
        );
    });

    it("names the access to a model beside its name where the call was refused", () => {
        expect(text("OpenCode", ["amazon-bedrock/a", "refused"])).toContain(
            "Check the model's name in eidnara.jsonc, which is written `provider/model`, that your account has access to it, and that it has credit left and is under its spending limit.",
        );
    });

    it("covers every way an AWS credential can be missing", () => {
        const model = "amazon-bedrock/global.anthropic.claude-haiku-4-5";
        expect(text("Pi", [model, "credential_missing"])).toContain(
            "Set `AWS_PROFILE`, or `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and `AWS_REGION`, in the environment that Pi starts from",
        );
        expect(text("Pi", [model, "aws_login"])).toContain("Run `aws sso login`");
        const profile = text("Pi", [model, "aws_credentials"]);
        expect(profile).not.toContain("sso login");
        expect(profile).toContain(
            "tries again by itself. If this stays, correct the profile or the proxy setting",
        );
    });

    it("offers no other model where that is no way out", () => {
        const harness = text("Pi", ["openai/gpt-6", "harness_unavailable"]);
        for (const [host, id] of [
            ["Pi", "pi"],
            ["OpenCode", "opencode"],
        ] as const) {
            const { release, install } = RUNNERS[id];
            expect(RUNS[host].release).toBe(release);
            expect(RUNS[host].install).toBe(install.charAt(0).toLowerCase() + install.slice(1));
        }
        // The doctor names the same releases: the README's table has ones that the daemon does not run.
        expect(harness).toEndWith(
            "It runs Pi 1.10.0, 1.11.0 or 1.12.0 under Node.js 24.24.0 alone for that, and can lack a verified copy, or a slow " +
                "disk kept it from verifying one in time. Eidnara tries again by itself. If this stays, run " +
                "`eidnara setup --harness pi`, which can fetch both, and open Pi again.",
        );
        expect(harness).not.toContain("Or choose another model");
        expect(text("OpenCode", ["openrouter/a", "provider_unsupported"])).toEndWith(
            "Choose a model of one of these with `eidnara setup`. If history_summarizer.fallback_models names this one, take it out of there by hand.",
        );
    });

    it("says of a provider with another address that the daemon does not call it, whatever the last try gave", () => {
        const failures = [
            { model: "anthropic/claude-a", cause: "harness_unavailable" },
            { model: "openai-codex/gpt-6", cause: "unavailable" },
        ];
        const gateway = "https://me:secret@gateway.example/a/key";
        const status = { model_failures: failures.slice(0, 1) };
        const shown = summarizerNotice(status, "OpenCode", undefined, { anthropic: gateway });
        expect(shown?.text).toBe(
            "The last try to summarize this session failed. Your configuration sends the calls to anthropic to " +
                "gateway.example, and Eidnara's daemon does not use that address, so it does not call `anthropic/claude-a`. " +
                "In `eidnara setup --harness opencode` answer `No summarizer`. Or name only models of providers that you call at their " +
                "own address, which get the text. In a long session, type /compact.",
        );
        expect(shown?.short).toBe(
            "Last summary failed: the daemon does not call anthropic/claude-a at your address",
        );
        const library = summarizerNotice(status, "OpenCode", undefined, {
            anthropic: OTHER_LIBRARY,
        });
        expect(library?.text).toBe(
            "The last try to summarize this session failed. OpenCode calls anthropic through another client library than " +
                "the provider's own, and Eidnara's daemon does not use that library, so it does not call " +
                "`anthropic/claude-a`. In `eidnara setup --harness opencode` answer `No summarizer`. Or name only models of providers " +
                "called by their own library, which get the text. In a long session, type /compact.",
        );
        expect(library?.short).toBe(
            "Last summary failed: OpenCode calls anthropic/claude-a through another client library",
        );
        // While nothing is known, the daemon asks no model, whether the last try failed or not.
        const unknown = summarizerNotice({}, "OpenCode", undefined, "unknown");
        expect(unknown?.short).toBe("No summaries: OpenCode has not named its providers yet");
        expect(unknown?.text).toContain("so Eidnara's daemon calls no model for this session");
        // Another provider's address changes nothing, and a name that every object has is none.
        const plain = summarizerNotice(status, "OpenCode");
        expect(summarizerNotice(status, "OpenCode", undefined, { openai: gateway })).toEqual(plain);
        expect(plain?.text).toContain("verified copy");
        const odd = { model_failures: [{ model: "constructor/a", cause: "unavailable" }] };
        expect(summarizerNotice(odd, "Pi")?.text).toContain("gave no answer in time");

        // Pi's own name of the provider counts, and Pi compacts by itself.
        const pi = summarizerNotice({ model_failures: failures }, "Pi", undefined, {
            anthropic: gateway,
            openai: gateway,
        })?.text;
        expect(pi).toContain(
            "so it does not call `openai-codex/gpt-6`. In `eidnara setup --harness pi` answer `No summarizer`",
        );
        expect(pi).toEndWith(
            "unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.",
        );
        expect(pi).not.toContain("Eidnara tries again by itself");
    });

    it("says why an address keeps the daemon from the model, and not that a credential is missing", () => {
        for (const [address, why] of [
            [UNSTATED_ADDRESS, "Eidnara cannot tell that this session calls anthropic"],
            [OTHER_THAN_FIRST, "This session calls anthropic at another address than the first"],
        ] as const) {
            const failures = {
                model_failures: [{ model: "anthropic/m", cause: "credential_missing" }],
            };
            const said = summarizerNotice(failures, "OpenCode", undefined, { anthropic: address });
            expect(said?.short).toBe(
                "Last summary failed: the daemon does not call anthropic/m for this session",
            );
            expect(said?.text).toContain(why);
            expect(said?.text).toContain("so it does not call `anthropic/m`.");
            expect(said?.text).not.toContain("no credential");
        }
    });

    it("says ahead of the first try that neither side has a key for the first model's provider", () => {
        const moved = { anthropic: NO_KEY };
        const untried = summarizerNotice({}, "OpenCode", undefined, moved);
        expect(untried).toEqual({
            short: "No summaries: the daemon has no key for anthropic",
            text:
                "Eidnara's daemon has no ANTHROPIC_API_KEY, this session shows none, and a sign-in inside OpenCode does not " +
                "serve for its calls, so this session gets no summaries. In a long session, type /compact. Set " +
                "ANTHROPIC_API_KEY where OpenCode starts, close every harness, run `eidnara daemon stop`, and start again. " +
                "Or put a summarizer model first whose provider the daemon has a key for, which then gets this session's text.",
            first: untried?.text as string,
            unasked: true,
        });
        // A try that failed for it changes nothing in what the user can do.
        const tried = failed(["anthropic/a", "credential_missing"]);
        expect(summarizerNotice(tried, "OpenCode", undefined, moved)).toEqual(untried);
        const pi = summarizerNotice({}, "Pi", undefined, moved, true)?.text;
        expect(pi).toContain("a sign-in inside Pi does not");
        expect(pi).not.toContain("/compact");
        expect(pi).toContain("names again, with the same variable. Or put ");
        expect(summarizerNotice({}, "OpenCode")).toBeUndefined();
    });

    it("says of a daemon that has not told its address that it has not, and names no address of the user's", () => {
        const status = {
            model_failures: [{ model: "amazon-bedrock/a", cause: "credential_missing" }],
        };
        const of = (isNamedDaemon: boolean) =>
            summarizerNotice(
                status,
                "Pi",
                undefined,
                { "amazon-bedrock": NOT_TOLD },
                isNamedDaemon,
            );
        expect(of(false)?.text).toBe(
            "The last try to summarize this session failed. Eidnara's daemon has not said yet at which address it calls " +
                "amazon-bedrock, so it does not call `amazon-bedrock/a` for this session. Eidnara asks it again with each " +
                "request. If this stays, close every harness, run `eidnara daemon stop`, and start again.",
        );
        expect(of(false)?.short).toBe(
            "Last summary failed: the daemon has not said yet where it calls amazon-bedrock/a",
        );
        expect(of(true)?.text).toEndWith(
            "If this stays, start the daemon that your host.connection_file names again where it was started.",
        );
    });

    it("names each model of the chain and says a shared step once", () => {
        const both = text(
            "OpenCode",
            ["openai/gpt-6", "unavailable"],
            ["anthropic/claude-haiku-4-5", "unusable_answer"],
        );
        expect(both).toBe(
            "The last try to summarize this session failed. The provider of `openai/gpt-6` could not be reached, gave no " +
                "answer in time, was busy, or is over a limit of your account. `anthropic/claude-haiku-4-5` gave no " +
                "summary that Eidnara could use: its answer did not pass the check, or the provider ended it, as a " +
                "content filter does. Eidnara tries again by itself. Or choose another model with `eidnara setup`.",
        );
    });

    // Rejects a text that sends the user to her account, or leaves open what stopped the summary.
    it("names the provider's content filter where the daemon does", () => {
        const failure = { model: "openai/gpt-6", cause: "unusable_answer", content_filter: true };
        const notice = summarizerNotice({ model_failures: [failure] }, "Pi");
        expect(notice?.text).toBe(
            "The last try to summarize this session failed. The content filter of the provider of `openai/gpt-6` ended the " +
                "summary of one part of this session. Eidnara tries again by itself, with a shorter part where it can. " +
                "Or choose another model with `eidnara setup`.",
        );
        expect(notice?.short).toBe(
            "Last summary failed: the content filter of openai/gpt-6 stopped it",
        );
        expect(notice?.text).not.toMatch(/credit|credential|access|account|key/i);
        for (const content_filter of [false, "true", undefined])
            expect(
                summarizerNotice({ model_failures: [{ ...failure, content_filter }] }, "Pi")?.text,
            ).toBe(text("Pi", ["openai/gpt-6", "unusable_answer"]));
    });

    // Rejects a text that leaves out whose limit it was, what it costs, or that another model of the provider meets it too,
    // and one that takes a number for a limit that is none or that stands beside another cause.
    it("names the limit of OpenCode's that ended the wait for a model, and no other number", () => {
        const model = "anthropic/claude-opus-5-5";
        const failure = { model, cause: "unavailable", harness_limit_ms: 30000 };
        const notice = summarizerNotice({ model_failures: [failure] }, "OpenCode");
        expect(notice?.short).toBe(
            "Last summary failed: anthropic/claude-opus-5-5 gave no answer within OpenCode's limit of 30000 ms",
        );
        expect(notice?.text).toBe(
            "The last try to summarize this session failed. `anthropic/claude-opus-5-5` gave no answer within the " +
                "30000 ms that `options.timeout` of its provider in OpenCode's configuration gives a whole request, so " +
                "Eidnara stopped waiting and asked for the call to be cancelled. The provider can bill such a call, and its " +
                "summary is lost. Eidnara tries again by itself, with a shorter part where it can. To give a summary more " +
                "time, raise that limit or take it out, and start OpenCode again; it holds for every model of that " +
                "provider. Or choose another model with `eidnara setup`.",
        );
        const plain = text("OpenCode", [model, "unavailable"]);
        for (const harness_limit_ms of [0, "1", 1.5, 600_000, -1, null, true])
            expect(
                summarizerNotice({ model_failures: [{ ...failure, harness_limit_ms }] }, "OpenCode")
                    ?.text,
                String(harness_limit_ms),
            ).toBe(plain as string);
        // The smallest and the largest limit that the daemon reports.
        for (const harness_limit_ms of [1, 599_999])
            expect(
                summarizerNotice({ model_failures: [{ ...failure, harness_limit_ms }] }, "OpenCode")
                    ?.short,
            ).toEndWith(`within OpenCode's limit of ${harness_limit_ms} ms`);
        for (const cause of ["refused", "unknown", "too_long"])
            expect(
                summarizerNotice({ model_failures: [{ ...failure, cause }] }, "OpenCode")?.text,
            ).toBe(text("OpenCode", [model, cause]) as string);
        // Two models of one run, the second with an outage: that Eidnara tries again is said once.
        const outage = { model: "openai/gpt-6", cause: "unavailable" };
        const both = summarizerNotice({ model_failures: [failure, outage] }, "OpenCode")?.text;
        expect(both?.split("Eidnara tries again by itself").length).toBe(2);
        expect(both).toContain("with a shorter part where it can. To give a summary more time");
        // Two models at their limits: each is named with its own, and what to do about a limit is said once.
        const second = { ...failure, model: "anthropic/sonnet", harness_limit_ms: 20000 };
        const twice = summarizerNotice({ model_failures: [failure, second] }, "OpenCode")?.text;
        expect(twice).toContain("within the 20000 ms");
        expect(twice?.split("To give a summary more time").length).toBe(2);
    });

    // Rejects a text that sends the user to a model with more room, which would be sent no more.
    it("names the bound of a request where the part was over it, and no other model", () => {
        const failure = { model: "openai/gpt-6", cause: "too_long", over_host_bound: true };
        const notice = summarizerNotice({ model_failures: [failure] }, "OpenCode");
        expect(notice?.text).toBe(
            "The last try to summarize this session failed. One part of this session is over the 512 KiB that Eidnara " +
                "sends in one request, so `openai/gpt-6` was not asked. Eidnara tries again by itself, with a shorter " +
                "part where it can.",
        );
        expect(notice?.short).toBe("Last summary failed: one part of the session is over 512 KiB");
    });

    // Rejects a doctor that sends the user to a larger model alone: it has the cause and not which of the two bounds it was.
    it("names both bounds where a part was too long and the doctor alone is asked", () => {
        const chain = ["openai/gpt-6"];
        const model_chain_digest = createHash("sha256").update(JSON.stringify(chain)).digest("hex");
        const models = [{ position: 1, cause: "too_long" }];
        const shown = summarizerDoctorText({ pi: { model_chain_digest, models } }, "Pi", chain);
        expect(shown).toBe(
            "The last try to summarize a session of Pi failed. The part of the history to summarize was longer than " +
                "`openai/gpt-6` takes, or than the 512 KiB that Eidnara sends in one request. Eidnara tries again by " +
                "itself, with a shorter part where it can. If this stays, choose a model that takes more with `eidnara setup`.",
        );
    });

    it("says each sentence once, whatever the causes and their order", () => {
        const count = (shown: string | undefined, sentence: string) =>
            (shown ?? "").split(sentence).length - 1;
        const models = ["openai/a", "amazon-bedrock/b", "anthropic/c", "openrouter/d"];
        for (const pair of [
            ["unavailable", "aws_credentials"],
            ["aws_credentials", "unusable_answer"],
            ["credential_missing", "credential_refused"],
            ["credential_refused", "harness_unavailable", "credential_missing"],
            ["unavailable", "credential_refused", "aws_credentials"],
            ["unavailable", "provider_unsupported"],
            ["too_long", "refused"],
            ["too_long", "aws_credentials"],
            ["harness_unavailable", "too_long", "unavailable"],
        ]) {
            const failures = pair.map((cause, at): [string, string] => [models[at] ?? "", cause]);
            const shown = text("Pi", ...failures);
            for (const sentence of [
                "Eidnara tries again by itself",
                "close every harness",
                "`eidnara setup`",
            ]) {
                expect(count(shown, sentence), `${pair}: ${sentence}`).toBeLessThanOrEqual(1);
            }
            if (pair.includes("aws_credentials"))
                expect(shown).toContain("If this stays, correct the profile or the proxy setting");
        }
        const filtered = { model: "openai/a", cause: "unusable_answer", content_filter: true };
        const profile = { model: "amazon-bedrock/b", cause: "aws_credentials" };
        for (const model_failures of [
            [filtered, profile],
            [profile, filtered],
        ])
            expect(summarizerNotice({ model_failures }, "Pi")?.text).toContain(
                "Eidnara tries again by itself, with a shorter part where it can. If this stays, correct the profile",
            );
        const keys = text(
            "Pi",
            ["openai/a", "credential_missing"],
            ["anthropic/c", "credential_refused"],
        );
        expect(keys).toContain("Set `OPENAI_API_KEY` in the environment that Pi starts from. Give");
        expect(keys).toContain("put `ANTHROPIC_API_KEY` right, close every harness");

        // Without names the first and the third step are one sentence, and the restart stands behind the last one said.
        const model_chain_digest = "0a".repeat(32);
        const causes = ["credential_refused", "aws_credentials", "credential_refused"];
        const placed = causes.map((cause, at) => ({ position: at + 1, cause }));
        const unnamed = summarizerDoctorText(
            { pi: { model_chain_digest, models: placed } },
            "Pi",
            undefined,
        );
        expect(unnamed).toContain("or put the key right. Eidnara tries again");
        expect(unnamed).toContain("correct the profile or the proxy setting, close every harness");
        expect(count(unnamed, "close every harness")).toBe(1);
    });

    it("has the first model with its step and a phrase for each other where nothing can scroll", () => {
        const three = failed(
            ["openai/a", "credential_missing"],
            ["anthropic/b", "unavailable"],
            ["google/c", "refused"],
        );
        const first = summarizerNotice(three, "Pi")?.first;
        expect(first).toStartWith(
            "The last try to summarize this session failed. The daemon could not call `openai/a`",
        );
        expect(first).toEndWith(
            "A later one does not step in. Also: anthropic/b does not answer; the call to google/c was refused.",
        );
        const one = summarizerNotice(failed(["openai/a", "credential_missing"]), "Pi");
        expect(one?.first).toBe(one?.text as string);
    });

    it("has words of its own for each cause that the daemon names", () => {
        const unknown = text("OpenCode", ["openai/a", "a cause of a later release"]);
        expect(unknown).toBe(
            "The last try to summarize this session failed. The call to `openai/a` failed. The daemon log has the reason.",
        );
        // A name that every object has is no cause and no provider.
        expect(text("OpenCode", ["openai/a", "constructor"])).toBe(unknown as string);
        expect(text("Pi", ["constructor/a", "credential_refused"])).toContain("put the key right");
        for (const cause of causes) {
            const own = text("OpenCode", ["openai/a", cause]);
            if (cause === "unknown") expect(own).toBe(unknown as string);
            else expect(own, cause).not.toBe(unknown as string);
        }
    });

    it("tells the doctor of a harness why its last run failed", () => {
        const chain = ["openai/gpt-6", "anthropic/claude-haiku-4-5"];
        // SHA-256 of ["openai/gpt-6","anthropic/claude-haiku-4-5"], as the daemon's model_chain_digest writes it.
        const model_chain_digest =
            "25a3570168bfb1fa43ff1bd8507d37c87d01871044160fc3045fbd039048c7c2";
        const failed = {
            opencode: { model_chain_digest, models: [{ position: 1, cause: "unavailable" }] },
            pi: {
                model_chain_digest,
                models: [
                    { position: 1, cause: "credential_missing" },
                    { position: 2, cause: "unusable_answer" },
                ],
            },
        };
        const named = summarizerDoctorText(failed, "Pi", chain);
        expect(named).toStartWith(
            "The last try to summarize a session of Pi failed. The daemon could not call `openai/gpt-6`: it has no credential for the provider, or another one than this session, or this session did not call the provider at its own address.",
        );
        expect(named).toContain("`anthropic/claude-haiku-4-5` gave no summary");
        expect(named).toContain("Set `OPENAI_API_KEY` in the environment");
        // The doctor cannot ask the harness for its addresses, and the daemon makes no call at a moved one.
        const moved =
            " calls that provider at an address that you moved, which the daemon does not use: `/eidnara-status` in that session names it then.";
        expect(named).toEndWith(`Or Pi${moved}`);
        const answered = summarizerDoctorText(failed, "OpenCode", chain);
        expect(answered).toContain("gave no answer in time");
        expect(answered).not.toContain("you moved");
        // The daemon's report has the cause alone, so the doctor names the limit of OpenCode's as what it can have been.
        const limit =
            " Or Eidnara stopped waiting at a limit of your own, `options.timeout` of that provider in OpenCode's configuration: `/eidnara-status` in that session names it then.";
        expect(answered).toEndWith(`Or choose another model with \`eidnara setup\`.${limit}`);
        const inPi = { pi: failed.opencode };
        expect(summarizerDoctorText(inPi, "Pi", chain)).toBe(
            answered?.replace(limit, "").replace("of OpenCode", "of Pi"),
        );
        expect(named).not.toContain("a limit of your own");
        const uncalled = [{ position: 1, cause: "harness_unavailable" }];
        const refused = summarizerDoctorText(
            { opencode: { model_chain_digest, models: uncalled } },
            "OpenCode",
            chain,
        );
        // The daemon answers another address as another credential, so this one is a missing copy.
        expect(refused).toContain(
            "It runs OpenCode 1.19.6 alone for that, and can lack a verified copy",
        );
        expect(refused).not.toContain("you moved");
        expect(refused).not.toContain("a limit of your own");
        expect(summarizerDoctorText({ pi: failed.pi }, "OpenCode", chain)).toBeUndefined();
        expect(summarizerDoctorText(undefined, "Pi", chain)).toBeUndefined();
        expect(summarizerDoctorText(failed, "Pi", [])).toBeUndefined();

        // A name from another chain could send the user to the wrong key.
        const unnamed = summarizerDoctorText(failed, "Pi", ["google/new", ...chain]);
        expect(unnamed).toStartWith(
            "The last try to summarize a session of Pi failed. That run had another model chain than your configuration has now, so its models are not named here. The daemon could not call the first model of your summarizer's chain: it has no credential for the provider, or another one than this session, or this session did not call the provider at its own address.",
        );
        expect(unnamed).toContain("Model 2 of your summarizer's chain gave no summary");
        expect(unnamed).toContain("Set the key in the environment");
        expect(unnamed).not.toMatch(/google|gpt-6|haiku|_API_KEY/);

        const unread = summarizerDoctorText(failed, "Pi", undefined);
        expect(unread).toStartWith(
            "The last try to summarize a session of Pi failed. Your configuration cannot be read, so its models are not named here. The daemon could not call the first model",
        );
        expect(unread).not.toContain("another model chain");
        expect(summarizerDoctorText(undefined, "Pi", undefined)).toBeUndefined();
    });

    it("reads the daemon's failed runs whole or not at all", () => {
        // The host's own gate is held to the same file.
        for (const good of shapes.accepted) {
            expect<unknown>(parseFailedRuns(good)).toEqual(good);
        }
        for (const bad of [undefined, ...shapes.refused]) {
            expect(parseFailedRuns(bad), JSON.stringify(bad)).toBeUndefined();
        }
    });

    it("keeps a model's name on its line and inside its quotes", () => {
        const notice = summarizerNotice(failed(["openai/a`\n\u001b[31mb", "refused"]), "OpenCode");
        expect(notice?.short).toBe("Last summary failed: the call to openai/a   [31mb was refused");
        expect(notice?.text).toContain("The call to `openai/a   [31mb` was refused");
    });
});

describe("refusedModelNotices", () => {
    const gpt = { named: "openai/gpt-6", taken: "openai/gpt-6.3-astra" };
    const opus = {
        named: "amazon-bedrock/claude-opus-5",
        taken: "amazon-bedrock/us.anthropic.claude-opus-5-6",
    };

    it("gives the whole id of the model Pi would have used, for the user to copy", () => {
        expect(refusedModelNotices({ models: [gpt, opus], summarizerStopped: false })).toEqual([
            {
                named: "openai/gpt-6",
                text:
                    "Pi has no model `openai/gpt-6`. It would use `openai/gpt-6.3-astra` instead, " +
                    "which is another model, so Eidnara did not send your text to it. To use that " +
                    "one, write the whole name in eidnara.jsonc. `eidnara setup` shows the models " +
                    "Pi has behind `Choose a summarizer model`.",
            },
            {
                named: "amazon-bedrock/claude-opus-5",
                text: expect.stringContaining("`amazon-bedrock/us.anthropic.claude-opus-5-6`"),
            },
        ]);
    });

    it("takes out of a name what would end its backticks or the line, and keeps the name as it is told apart", () => {
        const named = "openai/gpt-6`\u001b[31m";
        const [notice] = refusedModelNotices({
            models: [{ named, taken: "openai/gpt\n-6.3" }],
            summarizerStopped: false,
        });
        expect(notice?.text).toStartWith(
            "Pi has no model `openai/gpt-6  [31m`. It would use `openai/gpt -6.3` instead,",
        );
        expect(notice?.named).toBe(named);
    });

    it("says that no summaries come while the summarizer has no other model", () => {
        const [stopped] = refusedModelNotices({ models: [gpt], summarizerStopped: true });
        expect(stopped?.text).toEndWith("Until then this session gets no new summaries.");
        const [other] = refusedModelNotices({ models: [gpt], summarizerStopped: false });
        expect(other?.text).not.toContain("no new summaries");
    });
});
