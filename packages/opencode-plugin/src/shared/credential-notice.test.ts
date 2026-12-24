import { describe, expect, test } from "bun:test";
import { createCredentialNotices } from "./credential-notice";
import type { CredentialDifferences } from "./host-client";

const DAEMON = Uint8Array.of(1, 2);
const STOP = "Close every harness, run `eidnara daemon stop`, and start again.";
const anthropic = { history_summarizer: { model: "anthropic/claude-test" } };
const chain = (model: string, ...fallback_models: string[]) => ({
    history_summarizer: { model, fallback_models },
});
type Config = Parameters<ReturnType<typeof createCredentialNotices>["answered"]>[0];

/** The notice text that a process without earlier notices makes of `differences`. */
const told = (config: Config, differences: CredentialDifferences) =>
    createCredentialNotices().answered(config, differences, DAEMON);

describe("credential notices", () => {
    test("each difference has its own cause and steps", () => {
        expect(told(anthropic, { anthropic: "differs" })).toBe(
            "Eidnara's daemon was started with another ANTHROPIC_API_KEY than this session has, " +
                `so anthropic models cannot fold history or sort memories for it. ${STOP}`,
        );
        expect(told(chain("openai/gpt-test"), { openai: "absent_on_host" })).toBe(
            "Eidnara's daemon was started without the OPENAI_API_KEY that this session has, " +
                `so openai models cannot fold history or sort memories for it. ${STOP}`,
        );
        expect(told(chain("amazon-bedrock/model"), { "amazon-bedrock": "absent_on_route" })).toBe(
            "This session shows no AWS credentials, which Eidnara's daemon was started with, " +
                "so amazon-bedrock models cannot fold history or sort memories for it. " +
                "Start again from an environment that sets the same AWS credentials.",
        );
    });

    test("a daemon that the user's connection file names is restarted where it was started", () => {
        const config = { ...anthropic, host: { connection_file: "/run/eidnara/connection.json" } };
        for (const difference of ["differs", "absent_on_host"] as const) {
            const notice = told(config, { anthropic: difference });
            expect(notice).toEndWith(
                " Your host.connection_file names that daemon: restart it where it was started, " +
                    "with this session's credentials, and start again.",
            );
            expect(notice).not.toContain("daemon stop");
        }
        expect(told(config, { anthropic: "absent_on_route" })).toEndWith(
            " Start again from an environment that sets the same ANTHROPIC_API_KEY.",
        );
    });

    test("only a provider whose models have work for the session is named, and that work alone", () => {
        const all = { anthropic: "differs", openai: "differs" } as const;
        expect(told({}, all)).toBeUndefined();
        expect(told(chain("google/gemini-test"), all)).toBeUndefined();
        expect(told(anthropic, all)).not.toContain("OPENAI_API_KEY");
        expect(told(chain("openai-codex/gpt-test"), all)).toContain("another OPENAI_API_KEY");

        // The first model of the chain folds and sorts. A fallback folds alone.
        const both = chain("anthropic/claude-test", "openai/gpt-test");
        const notice = told(both, all);
        expect(notice).toContain("so anthropic models cannot fold history or sort memories for it");
        expect(notice).toContain("so openai models cannot fold history for it");
        expect(notice?.split(STOP)).toHaveLength(2);

        const noFold = { ...both, compaction: { enabled: false } };
        expect(told(noFold, all)).toContain("so anthropic models cannot sort memories for it");
        expect(told(noFold, { openai: "differs" })).toBeUndefined();
        const noSort = { ...both, memory: { enabled: false } };
        expect(told(noSort, all)).toContain("so anthropic models cannot fold history for it");
        expect(told({ ...noFold, memory: { enabled: false } }, all)).toBeUndefined();
    });

    test("one instance speaks once for each provider and daemon", () => {
        const { answered } = createCredentialNotices();
        const differs = { anthropic: "differs" } as const;
        expect(answered(anthropic, {}, DAEMON)).toBeUndefined();
        expect(answered(anthropic, differs, DAEMON)).toBeDefined();
        expect(answered(anthropic, differs, DAEMON)).toBeUndefined();
        const next = answered(chain("openai/gpt-test"), { ...differs, openai: "differs" }, DAEMON);
        expect(next).toContain("OPENAI");
        expect(next).not.toContain("ANTHROPIC");
        expect(answered(anthropic, differs, Uint8Array.of(9))).toBeDefined();
    });

    test("what no user has seen waits, all of it, until it is shown once", () => {
        const { answered, deliver } = createCredentialNotices();
        const shown: string[] = [];
        const show = (seen: boolean) => (notice: string) => {
            shown.push(notice);
            return seen;
        };
        const both = chain("anthropic/claude-test", "openai/gpt-test");
        answered(both, { anthropic: "differs" }, DAEMON);
        answered(both, { anthropic: "differs", openai: "differs" }, DAEMON);
        deliver(show(false));
        expect(() =>
            deliver(() => {
                throw new Error("a replaced context");
            }),
        ).toThrow();
        deliver(show(true));
        deliver(show(true));
        expect(shown).toHaveLength(2);
        expect(shown[1]).toBe(shown[0] as string);
        expect(shown[1]).toContain("ANTHROPIC_API_KEY");
        expect(shown[1]).toContain("OPENAI_API_KEY");
    });

    test("what waits follows the latest route, and is not said again once it was shown", () => {
        const { answered, deliver } = createCredentialNotices();
        const shown: string[] = [];
        const show = (notice: string) => shown.push(notice) > 0;
        answered(anthropic, { anthropic: "absent_on_route" }, DAEMON);
        // The session has a key now, and it is not the daemon's.
        const next = answered(anthropic, { anthropic: "differs" }, DAEMON);
        expect(next).toEndWith(STOP);
        // A route that was not compared says nothing.
        expect(answered(anthropic, undefined, DAEMON)).toBeUndefined();
        deliver(show);
        expect(shown).toEqual([next as string]);
        expect(answered(anthropic, { anthropic: "absent_on_host" }, DAEMON)).toBeUndefined();
        deliver(show);
        expect(shown).toHaveLength(1);
    });

    test("what waits goes unshown once another daemon answers, or once the provider agrees", () => {
        for (const [differences, daemon] of [
            [{}, Uint8Array.of(9)],
            [undefined, Uint8Array.of(9)],
            [{}, DAEMON],
        ] as const) {
            const { answered, deliver } = createCredentialNotices();
            answered(anthropic, { anthropic: "differs" }, DAEMON);
            answered(anthropic, differences, daemon);
            deliver(() => {
                throw new Error("nothing waits");
            });
            // No user has seen the notice, so a later answer with the same difference makes it again.
            expect(answered(anthropic, { anthropic: "differs" }, daemon)).toBeDefined();
        }
    });
});
