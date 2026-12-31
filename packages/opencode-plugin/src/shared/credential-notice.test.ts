import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import productionInputs from "../../../../release/production-inputs.lock.json";
import { createRouteNotices, foldsNothing, unservedByAnswer } from "./credential-notice";
import { _resetHarnessForTesting, setHarness } from "./harness";
import { anyRelease } from "./harness-closure-fit";
import {
    type CredentialDifferences,
    MOVED_CLAIM,
    type RouteAnswer,
    sourceClaims,
} from "./host-client";
import { selectAwsSource } from "./host-client/aws-source";
import { MODEL_EXECUTION_PROVIDERS } from "./host-client/credential-fingerprint";
import { readRouteAnswer } from "./host-client/route-answer";
import {
    credentialName,
    NO_KEY,
    NOT_TOLD,
    OTHER_LIBRARY,
    OTHER_THAN_FIRST,
    UNSTATED_ADDRESS,
} from "./moved-address";
import { openCodeAddresses } from "./provider-address";
import { pinnedReleases, type Withheld } from "./runner-notice";

const DAEMON = Uint8Array.of(1, 2);
const STOP = "Close every harness, run `eidnara daemon stop`, and start again.";
const COMPACT = "In a long session, type /compact.";
const UNSAVED = "this session saves no memories by itself";
const UNREVIEWED = "the memory reviewer gets nothing new of this session";
const KEYS = { AWS_ACCESS_KEY_ID: "AKIA", AWS_SECRET_ACCESS_KEY: "secret", OPENAI_API_KEY: "sk" };
const anthropic = { history_summarizer: { model: "anthropic/claude-test" } };
const chain = (model: string, ...fallback_models: string[]) => ({
    history_summarizer: { model, fallback_models },
});
type Config = Parameters<ReturnType<typeof createRouteNotices>["answered"]>[0];

/** The notices of a process that offers the daemon a runner, or of one that says why it has none. */
const routeNotices = (withheld?: Withheld) => createRouteNotices(() => withheld);

/** The same, asked with what the answers say of the credentials alone. */
function credentialNotices() {
    const { answered, deliver } = routeNotices();
    return {
        answered: (
            config: Config,
            credentialDifferences: CredentialDifferences | undefined,
            daemon: Uint8Array,
        ) => answered(config, credentialDifferences ? { credentialDifferences } : {}, daemon),
        deliver,
    };
}

/** The notice text that a process without earlier notices makes of `differences`. */
const told = (config: Config, differences: CredentialDifferences) =>
    routeNotices().answered(config, { credentialDifferences: differences }, DAEMON);

// Rejects a notice for each route, one in a session whose plugin has named its own file, one that outlives its cause, one
// that goes by the route of another project, and one that another instance of the process has taken along.
test("the file by which the daemon reads memory as off is told once in each instance, where the plugin reads it as on", () => {
    const on = readRouteAnswer({});
    for (const [cause, says] of [
        ["switch", "(memory.enabled counts as false in the checkout root's file eidnara.jsonc"],
        ["unread_file", "(Eidnara cannot read the checkout root's file eidnara.jsonc"],
        ["a_later_cause", "(memory is off in the checkout root's file eidnara.jsonc"],
    ] as const) {
        const off = readRouteAnswer({
            memory_off: { cause, tier: "checkout_root", file: "eidnara.jsonc" },
        });
        const shownByProcess = new Set<string>();
        for (const _instance of [1, 2]) {
            const notices = createRouteNotices(() => undefined, undefined, shownByProcess);
            const answered = (config: Config, answer: RouteAnswer, isOfProject = true) =>
                notices.answered(config, answer, DAEMON, {}, isOfProject);
            const shown: string[] = [];
            const show = (text: string) => shown.push(text) > 0;
            expect(answered({ memory: { enabled: false } }, off)).toBeUndefined();
            expect(answered({}, off, false)).toBeUndefined();
            expect(answered({}, off)).toContain(says);
            expect(answered({}, on)).toBeUndefined();
            expect(notices.deliver(show)).toBe(false);

            answered({}, off);
            // A route of another project takes nothing back.
            answered({}, on, false);
            for (const _ of [1, 2]) {
                notices.deliver(show);
                answered({}, off);
            }
            expect(shown).toHaveLength(1);
            for (const part of [says, "it holds from this session's start", "start a new session"])
                expect(shown[0]).toContain(part);
        }
    }
});

describe("credential notices", () => {
    beforeEach(_resetHarnessForTesting);
    afterEach(_resetHarnessForTesting);

    test("each provider that the daemon calls has a name for its credential", () => {
        expect(credentialName("mistral")).toBe("credential for mistral");
        for (const provider of MODEL_EXECUTION_PROVIDERS)
            expect(credentialName(provider)).not.toStartWith("credential for");
    });

    test("each difference has its own cause and steps", () => {
        expect(told(anthropic, { anthropic: "differs" })).toBe(
            "Eidnara's daemon works with other credentials than the ANTHROPIC_API_KEY of this session, " +
                `so anthropic models cannot fold history for it, and ${UNSAVED}. ${COMPACT} ${STOP}`,
        );
        expect(told(chain("openai/gpt-test"), { openai: "absent_on_host" })).toBe(
            "Eidnara's daemon was started without the OPENAI_API_KEY that this session has, " +
                `so openai models cannot fold history or sort memories for it. ${COMPACT} ${STOP}`,
        );
        expect(told(chain("amazon-bedrock/model"), { "amazon-bedrock": "absent_on_route" })).toBe(
            "This session shows no AWS credentials, which Eidnara's daemon was started with, " +
                "so amazon-bedrock models cannot fold history or sort memories for it. " +
                `${COMPACT} Start again from an environment that sets the same AWS credentials.`,
        );
        // Pi compacts by itself there, and a session that nothing folds anyhow loses no folds.
        const unfolded = { ...anthropic, compaction: { enabled: false } };
        expect(told(unfolded, { anthropic: "differs" })).not.toContain(COMPACT);
        setHarness("pi");
        expect(told(anthropic, { anthropic: "differs" })).toEndWith(`${UNSAVED}. ${STOP}`);
    });

    test("a provider with another address is told with what is lost first, and what helps in each harness", () => {
        const moved = (config: Config, address: string, difference: "differs" | "absent_on_host") =>
            routeNotices().answered(
                config,
                { credentialDifferences: { anthropic: difference } },
                DAEMON,
                { anthropic: address },
            );
        const gateway = "https://me:secret@gateway.example:8443/a/key?k=1";
        const where =
            "our configuration sends the calls to anthropic to gateway.example:8443, and Eidnara's daemon " +
            "does not use that address, so anthropic models cannot fold history for it";
        const other =
            "only models of providers that you call at their own address, which get the text";
        const openCode = moved(anthropic, gateway, "differs");
        expect(openCode).toBe(
            "This session is not compacted where setup turned OpenCode's own compaction off: " +
                `y${where}, and ${UNSAVED}. ${COMPACT} In \`eidnara setup --harness opencode\` answer \`No summarizer\`. Or name ${other}.`,
        );
        expect(openCode?.length).toBeLessThanOrEqual(512);
        // The daemon has no key of its own there, and to start it with one would help nobody.
        expect(moved(anthropic, gateway, "absent_on_host")).toContain(
            "so anthropic models cannot fold history or sort memories for it. In a long",
        );
        setHarness("pi");
        expect(moved(anthropic, gateway, "differs")).toBe(
            `Y${where}, and ${UNSAVED}. In \`eidnara setup --harness pi\` answer \`No summarizer\`, and Pi compacts by itself unless you turned that off in its ` +
                `own settings. Or name ${other}.`,
        );
        _resetHarnessForTesting();

        // OpenCode names no address there, so the text says nothing of one, nor of the user's configuration.
        const library = moved(anthropic, OTHER_LIBRARY, "differs");
        expect(library).toBe(
            "This session is not compacted where setup turned OpenCode's own compaction off: OpenCode calls " +
                "anthropic through another client library than the provider's own, and Eidnara's daemon does not use that library, " +
                `so anthropic models cannot fold history for it, and ${UNSAVED}. ${COMPACT} ` +
                "In `eidnara setup --harness opencode` answer `No summarizer`. Or name only models of providers called by their own library, which get the " +
                "text.",
        );
        expect(library?.length).toBeLessThanOrEqual(512);

        const region = routeNotices().answered(
            chain("amazon-bedrock/m"),
            { credentialDifferences: { "amazon-bedrock": "differs" } },
            DAEMON,
            { "amazon-bedrock": "region us-east-1" },
        );
        expect(region).toContain(
            "to amazon-bedrock to region us-east-1, and Eidnara's daemon does not use that region",
        );
        // The user has moved nothing away from the provider, and the daemon can be started for his region.
        expect(region).toEndWith(
            "Set AWS_REGION to that region where OpenCode starts, close every harness, run `eidnara daemon stop`, and start " +
                "again.",
        );
        expect(region).not.toContain("summarizer model");
        expect(region?.length).toBeLessThanOrEqual(512);

        // A slash in a password ends the host for a parser, and anything can stand in the place of a region.
        for (const [provider, address, shown] of [
            ["anthropic", "https://user/pa@ss@gateway.example/v1", "to another address, and"],
            ["anthropic", "https://user:12?secret@gateway.example", "to another address, and"],
            ["anthropic", "https://user:12#secret@gateway.example", "to another address, and"],
            ["anthropic", "https://user\\secret@gateway.example", "to another address, and"],
            // A parser drops the part in front of a `..`, and with it the sign that says where the host stands.
            [
                "anthropic",
                "https://user:1234/secret@gateway.example/../v1",
                "to another address, and",
            ],
            [
                "anthropic",
                "https:/user:1234/secret@gateway.example/../v1",
                "to another address, and",
            ],
            ["anthropic", "https://user:secret@gateway.example/v1", "to gateway.example, and"],
            ["amazon-bedrock", "region us-gov-west-1", "to region us-gov-west-1, and"],
            ["anthropic", "gateway", "to another address, and"],
            ["amazon-bedrock", "region sk-ant-secret", "to another region, and"],
        ] as const) {
            const text = routeNotices().answered(
                chain(`${provider}/m`),
                { credentialDifferences: { [provider]: "differs" } },
                DAEMON,
                { [provider]: address },
            );
            expect(text).toContain(shown);
            expect(text).not.toMatch(/user|secret|pa@ss|1234/);
        }

        setHarness("pi");
        expect(
            routeNotices().answered(
                chain("amazon-bedrock/m"),
                { credentialDifferences: { "amazon-bedrock": "differs" } },
                DAEMON,
                { "amazon-bedrock": gateway },
            ),
        ).toEndWith(
            ". Name that address in AWS_ENDPOINT_URL_BEDROCK_RUNTIME where Pi starts, with no @ behind its host and " +
                "in place of AWS_USE_FIPS_ENDPOINT, close every harness, run `eidnara daemon stop`, and start again. " +
                `Or run \`eidnara setup --harness pi\` and name ${other}. Or answer \`No summarizer\`, and Pi compacts by ` +
                "itself unless you turned that off in its own settings.",
        );
        // `eidnara daemon stop` does not end a daemon that the user has named.
        const atNamed = routeNotices().answered(
            { ...chain("amazon-bedrock/m"), host: { connection_file: "/run/eidnara.json" } },
            { credentialDifferences: { "amazon-bedrock": "differs" } },
            DAEMON,
            { "amazon-bedrock": gateway },
        );
        expect(atNamed).toContain(
            "and start the daemon that your host.connection_file names again, with the same variable. Or ",
        );
        expect(atNamed).not.toContain("daemon stop");
        _resetHarnessForTesting();

        // No other provider of the chain steps in for it, nor for a key that the daemon does not have.
        const second = chain("anthropic/claude-test", "openai/gpt-test");
        expect(moved(second, gateway, "differs")).toBe(openCode);
        expect(told(second, { anthropic: "absent_on_host" })).toContain(COMPACT);
        expect(told(second, { openai: "differs" })).not.toContain(COMPACT);

        // No model is named, or the provider is none of the chain.
        expect(moved({}, gateway, "differs")).toBeUndefined();
        expect(moved(chain("openai/gpt-test"), gateway, "differs")).toBeUndefined();
    });

    test("each instance tells of its own address, and one tells for all of the process's credentials", () => {
        const shownByProcess = new Set<string>();
        const instance = () => createRouteNotices(() => undefined, undefined, shownByProcess);
        const [first, second] = [instance(), instance()];
        const said: string[] = [];
        const show = (text: string) => {
            said.push(text);
            return true;
        };
        const differs = {
            credentialDifferences: { anthropic: "differs", openai: "differs" },
        } as const;
        const both = chain("anthropic/a", "openai/b");
        for (const [notices, host] of [
            [first, "one.example"],
            [second, "two.example"],
            [first, "one.example"],
        ] as const) {
            notices.answered(both, differs, DAEMON, { anthropic: `https://${host}` });
            while (notices.deliver(show));
        }
        // The two causes and their steps have no room in one text, so the second one waited for its own.
        expect(said).toHaveLength(3);
        expect(said[0]).toContain("to one.example");
        expect(said[0]).not.toContain("OPENAI_API_KEY");
        expect(said[1]).toContain("than the OPENAI_API_KEY");
        expect(said[2]).toContain("to two.example");
        expect(said[2]).not.toContain("OPENAI_API_KEY");

        // One that waits in both is shown by the first that can, and by it alone.
        const [third, fourth] = [instance(), instance()];
        for (const notices of [third, fourth])
            notices.answered(
                anthropic,
                { credentialDifferences: { anthropic: "differs" } },
                Uint8Array.of(9),
            );
        third.deliver(show);
        fourth.deliver(show);
        expect(said).toHaveLength(4);
    });

    test("a session without a key that the daemon lacks too is told why it has no summaries, and who would get the text", () => {
        const env = { OPENAI_API_KEY: "sk" };
        const answer = (differences = {}, source: Record<string, string> = env) =>
            readRouteAnswer(
                { credential_differences: differences },
                sourceClaims(new Uint8Array(32), "opencode", source, selectAwsSource(source)),
            );
        const text = (config: Config, answered = answer()) =>
            routeNotices().answered(config, answered, DAEMON);
        const both = chain("anthropic/claude-test", "openai/gpt-test");
        const notice = text(both);
        expect(notice).toBe(
            "Eidnara's daemon has no ANTHROPIC_API_KEY, this session shows none, and a sign-in inside OpenCode does not " +
                "serve for its calls, so this session gets no summaries and has no memories sorted. " +
                `${COMPACT} Set ANTHROPIC_API_KEY where OpenCode starts, close every harness, run \`eidnara daemon stop\`, ` +
                "and start again. Or put a summarizer model first whose provider the daemon has a key for, which then gets " +
                "this session's text.",
        );
        expect(notice?.length).toBeLessThanOrEqual(512);
        expect(foldsNothing(both, answer())).toBe(true);
        expect(text(anthropic)).toBe(notice);

        // The first model decides. One that stands behind it is asked only where the first one's call failed.
        const turned = chain("openai/gpt-test", "anthropic/claude-test");
        expect(text(turned)).toBeUndefined();
        expect(foldsNothing(turned, answer())).toBe(false);
        // The daemon has the key, or says nothing of keys.
        expect(text(anthropic, answer({ anthropic: "absent_on_route" }))).toContain(
            "This session shows no ANTHROPIC_API_KEY, which",
        );
        expect(text(anthropic, answer({ anthropic: "a_later_word" }))).toBeUndefined();
        expect(text(anthropic, readRouteAnswer({}))).toBeUndefined();
        expect(foldsNothing(anthropic, readRouteAnswer({}))).toBe(false);

        // OpenCode lists no provider that it has no key for, so the session states no address of it either, and what is typed
        // is not taken then. That is told of a model behind the first one too, by the key and not by the address.
        const unlisted: RouteAnswer = {
            ...answer(),
            addressDifferences: { anthropic: "absent_on_route" },
        };
        const untaken = text(anthropic, unlisted);
        expect(untaken).toBe(
            notice?.replace(" and has no memories sorted.", `, and ${UNSAVED}.`) as string,
        );
        expect(untaken?.length).toBeLessThanOrEqual(512);
        expect(text(turned, unlisted)).toBe(
            "Eidnara's daemon has no ANTHROPIC_API_KEY, this session shows none, and a sign-in inside OpenCode does not " +
                `serve for its calls, so ${UNSAVED}. Set ANTHROPIC_API_KEY where OpenCode starts, close every harness, run ` +
                "`eidnara daemon stop`, and start again. Or name no model of anthropic in your configuration.",
        );
        const runs = { ...unlisted, harnessUnavailable: "descriptor_absent" };
        expect(text(anthropic, runs)).toContain(
            ` Its calls also need a key, so ${UNSAVED}: set ANTHROPIC_API_KEY where OpenCode starts. ${STOP}`,
        );
        const reviewed = {
            ...anthropic,
            memory: { auto_capture: false },
            memory_reviewer: { enabled: true },
        };
        expect(text(reviewed, unlisted)).toContain(`gets no summaries, and ${UNREVIEWED}.`);

        // What the user turned off is not missed.
        const unfolded = { ...anthropic, compaction: { enabled: false } };
        expect(text(unfolded)).toContain("so this session has no memories sorted. Set ANTHROPIC");
        const uncaptured = { memory: { auto_capture: false } };
        expect(text({ ...anthropic, ...uncaptured })).toContain("gets no summaries. In a long");
        expect(text({ ...unfolded, ...uncaptured })).toBeUndefined();
        expect(text({})).toBeUndefined();

        // The status has it by the same look, also where nothing was tried yet, and says nothing where nothing is known.
        let list: readonly string[] | undefined = [];
        const known = () => list;
        const unserved = (config: Config, answered = answer()) =>
            unservedByAnswer(config, answered, {}, known)();
        expect(unserved(both)).toEqual({ anthropic: NO_KEY });
        expect(unserved(turned)).toEqual({});
        expect(unserved(both, unlisted)).toEqual({ anthropic: NO_KEY });
        expect(unserved(turned, unlisted)).toEqual({});
        expect(unserved(anthropic, answer({}, { ANTHROPIC_API_KEY: "sk" }))).toEqual({});
        expect(unserved(anthropic, readRouteAnswer({}))).toEqual({});
        expect(unserved(unfolded)).toEqual({});
        const runnerless = { ...answer(), harnessUnavailable: "descriptor_absent" };
        expect(unserved(both, runnerless)).toEqual({});
        expect(unservedByAnswer(both, readRouteAnswer({}), undefined, known)()).toBe("unknown");
        const elsewhere = { openai: "https://gateway.example" };
        const two = unservedByAnswer(both, answer({ openai: "differs" }), elsewhere, known);
        expect(two()).toEqual({ anthropic: NO_KEY, ...elsewhere });
        // The daemon can go by another list now, though no route was opened anew.
        list = undefined;
        expect(two()).toEqual(elsewhere);
        expect(unserved(both)).toEqual({});

        // Once for a daemon and a list, and again for the next one of either.
        const shownByProcess = new Set<string>();
        const shown: string[] = [];
        const show = (config: Config, daemon: number, differences = {}) => {
            // Two instances of the plugin, whose lists can be two, share what the process has shown.
            const notices = createRouteNotices(() => undefined, undefined, shownByProcess);
            notices.answered(config, answer(differences), Uint8Array.of(daemon));
            notices.deliver((said) => shown.push(said) > 0);
            return shown.length;
        };
        expect([show(both, 1), show(both, 1), show(both, 2), show(anthropic, 2)]).toEqual([
            1, 1, 2, 3,
        ]);
        // Where the provider stands second its difference is told, and that silences nothing once it stands first.
        expect(show(turned, 3, { anthropic: "absent_on_route" })).toBe(4);
        expect(show(both, 3, { anthropic: "absent_on_route" })).toBe(5);
        expect(shown[3]).not.toContain(COMPACT);
        expect(shown[4]).toContain(COMPACT);

        setHarness("pi");
        const pi = text(both);
        expect(pi).toContain("a sign-in inside Pi does not");
        expect(pi).not.toContain(COMPACT);
        const named = { ...both, host: { connection_file: "/run/eidnara.json" } };
        expect(text(named)).toContain(
            "Set ANTHROPIC_API_KEY where Pi starts, and start the daemon that your host.connection_file names again, " +
                "with the same variable. Or put",
        );
    });

    test("a session has no summaries where the daemon refuses the first model of its chain", () => {
        const both = chain("anthropic/claude-test", "openai/gpt-test");
        const nothing = (config: Config, answer: RouteAnswer) => foldsNothing(config, answer);
        for (const [config, differences, expected] of [
            [anthropic, { anthropic: "differs" }, true],
            [anthropic, { anthropic: "absent_on_host" }, true],
            [anthropic, { anthropic: "absent_on_route" }, true],
            [anthropic, { openai: "differs" }, false],
            [anthropic, {}, false],
            // The next provider of the chain steps in for none of these.
            [both, { anthropic: "absent_on_host" }, true],
            [both, { anthropic: "absent_on_route" }, true],
            [both, { anthropic: "differs" }, true],
            [both, { openai: "differs" }, false],
            // Eidnara folds nothing there by the user's own setting, and OpenCode compacts by itself.
            [{}, { anthropic: "differs" }, false],
            [{ ...anthropic, compaction: { enabled: false } }, { anthropic: "differs" }, false],
        ] as const)
            expect([config, nothing(config, { credentialDifferences: differences })]).toEqual([
                config,
                expected,
            ]);
        // An older host compares nothing, and one without a runner calls no provider.
        expect(nothing(anthropic, {})).toBe(false);
        expect(nothing(anthropic, { harnessUnavailable: "descriptor_absent" })).toBe(true);
    });

    // The daemon refuses such a claim with the code behind which a chain ends:
    // `credential_snapshot_must_match_before_backend_spawn` and
    // `a_refused_send_ends_the_firing_at_the_first_model` in the Rust tests.
    test.each([
        ["an address", { options: { baseURL: "https://gateway.example" } }, "gateway.example"],
        [
            "another client library",
            { models: { m: { api: { npm: "@ai-sdk/gateway" } } } },
            "another client library",
        ],
        ["a region", { options: { region: "us-west-2" } }, "region us-west-2"],
    ])("%s of the first provider ends the chain, and that of the second leaves the first one's summaries", (_, configured, place) => {
        const env = { ...KEYS, AWS_REGION: "us-east-1" };
        const config = chain("amazon-bedrock/m", "openai/gpt-test");
        const addresses = openCodeAddresses([{ id: "amazon-bedrock", ...configured }], env);
        const claims = sourceClaims(
            new Uint8Array(32),
            "opencode",
            env,
            selectAwsSource(env),
            Object.keys(addresses),
        );
        expect(claims["amazon-bedrock"]).toBe(MOVED_CLAIM);
        expect(claims.openai).not.toBe(MOVED_CLAIM);
        const answer = { credentialDifferences: { "amazon-bedrock": "differs" } } as const;
        expect(foldsNothing(config, answer)).toBe(true);
        const notice = routeNotices().answered(config, answer, DAEMON, addresses);
        expect(notice).toContain(place);
        expect(notice).toContain("This session is not compacted");
        expect(notice).toContain(COMPACT);

        const second = chain("openai/gpt-test", "amazon-bedrock/m");
        expect(foldsNothing(second, answer)).toBe(false);
        const unlearned = routeNotices().answered(second, answer, DAEMON, addresses);
        expect(unlearned).toContain(place);
        expect(unlearned).toContain(UNSAVED);
        expect(unlearned).not.toContain("not compacted");
        expect(unlearned).not.toContain(COMPACT);
    });

    // The daemon refuses the call and binds the session without capture then:
    // `a_model_call_is_made_only_for_a_route_whose_address_agrees_and_is_not_moved` and
    // `a_session_with_other_keys_gives_no_text_to_a_model_and_takes_none` in the Rust tests.
    test("an address that is not stated, or not the first session's, loses what another key loses, and says why", () => {
        const both = chain("anthropic/claude-test", "openai/gpt-test");
        const answer = (addressDifferences: RouteAnswer["addressDifferences"]): RouteAnswer => ({
            credentialDifferences: {},
            addressDifferences: { google: "absent_on_route", ...addressDifferences },
        });
        const tell = (config: Config, found: RouteAnswer) =>
            routeNotices().answered(config, found, DAEMON);
        const lost = `so anthropic models cannot fold history for it, and ${UNSAVED}`;
        const unstated =
            "Eidnara cannot tell that this session calls anthropic at the provider's own address";
        const absent = answer({ anthropic: "absent_on_route" });
        expect(tell(both, absent)).toBe(
            "This session is not compacted where setup turned OpenCode's own compaction off: " +
                `${unstated}, ${lost}. ${COMPACT} Name only models of other providers, which get the text. ` +
                "Or have OpenCode list anthropic (`disabled_providers`, `enabled_providers`): then anthropic gets it.",
        );
        const first =
            "his session calls anthropic at another address than the first session that Eidnara's daemon had of " +
            "this harness, and the daemon goes by the first one";
        const differs = answer({ anthropic: "differs" });
        expect(tell(both, differs)).toEndWith(`t${first}, ${lost}. ${COMPACT} ${STOP}`);
        const named = { ...both, host: { connection_file: "/run/connection.json" } };
        expect(tell(named, differs)).toEndWith(
            " Restart the daemon that your host.connection_file names.",
        );
        for (const found of [absent, differs]) {
            expect(tell(both, found)?.length).toBeLessThanOrEqual(512);
            expect(foldsNothing(both, found)).toBe(true);
        }
        // The first model's provider alone ends the chain. Capture ends for each provider that is asked.
        const second = answer({ openai: "absent_on_route" });
        expect(foldsNothing(both, second)).toBe(false);
        const unlearned = tell(both, second);
        expect(unlearned).toContain(`so openai models cannot fold history for it, and ${UNSAVED}.`);
        expect(unlearned).not.toContain("not compacted");
        expect(tell(anthropic, second)).toBeUndefined();
        // No harness has each provider, so what is not stated counts for no model that nobody named yet. Another address
        // does, as another key does, and so does either for a model that is named for something else than summaries.
        expect(tell({}, absent)).toBeUndefined();
        expect(tell({}, differs)).toBe(`T${first}, so ${UNSAVED}. ${STOP}`);
        const reviewed = { memory_reviewer: { enabled: true, model: "anthropic/claude-test" } };
        expect(tell(reviewed, absent)).toContain(`${unstated}, so ${UNSAVED}.`);
        // One that the user moved is told there as well, though no model summarizes.
        const moved: RouteAnswer = { credentialDifferences: { anthropic: "differs" } };
        const gateway = { anthropic: "https://gateway.example" };
        const toldOf = (config: Config) => routeNotices().answered(config, moved, DAEMON, gateway);
        expect(toldOf(reviewed)).toContain(
            `gateway.example, and Eidnara's daemon does not use that`,
        );
        expect(toldOf(reviewed)).toContain(`so ${UNSAVED}.`);
        expect(toldOf({})).toBeUndefined();
        setHarness("pi");
        expect(tell(both, absent)).toBe(
            `${unstated}, ${lost}. Start Pi with its extensions, and without one that makes the calls to anthropic itself. ` +
                "Or, with them, name only models of other providers, which get the text.",
        );
        expect(tell(both, differs)).toBe(`T${first}, ${lost}. ${STOP}`);
    });

    test("a key that differs is told ahead of the address, and with what the address takes beside it", () => {
        for (const difference of ["absent_on_host", "absent_on_route"] as const) {
            const credentialDifferences = { anthropic: difference };
            const alone = told(anthropic, credentialDifferences);
            expect(alone).toContain("cannot fold history or sort memories for it.");
            const both = routeNotices().answered(
                anthropic,
                { credentialDifferences, addressDifferences: { anthropic: "absent_on_route" } },
                DAEMON,
            );
            expect(both).toBe(
                alone?.replace(" or sort memories for it.", ` for it, and ${UNSAVED}.`) as string,
            );
        }
        // Without a model that sorts, the key that the daemon lacks costs nothing, and neither does the address.
        const found = {
            credentialDifferences: { anthropic: "absent_on_host" },
            addressDifferences: { anthropic: "absent_on_route" },
        } as const;
        expect(routeNotices().answered({}, found, DAEMON)).toBeUndefined();
        const other = { ...found, addressDifferences: { anthropic: "differs" } } as const;
        expect(routeNotices().answered({}, other, DAEMON)).toContain(`so ${UNSAVED}.`);
    });

    test("what an address takes beside a key is told in each instance, and the key alone once in the process", () => {
        const shown = new Set<string>();
        const instance = (addressDifferences: RouteAnswer["addressDifferences"]) => {
            const notices = createRouteNotices(() => undefined, undefined, shown);
            const credentialDifferences = { anthropic: "absent_on_host" } as const;
            const answer = { credentialDifferences, addressDifferences };
            const text = notices.answered(anthropic, answer, DAEMON);
            notices.deliver(() => true);
            return text;
        };
        expect(instance({})).toContain("cannot fold history or sort memories");
        expect(instance({})).toBeUndefined();
        expect(instance({ anthropic: "absent_on_route" })).toContain(UNSAVED);
        expect(instance({ anthropic: "absent_on_route" })).toContain(UNSAVED);
    });

    test("the status has each address that the daemon does not go by, where the key is its own", () => {
        const both = chain("anthropic/claude-test", "openai/gpt-test");
        const answer: RouteAnswer = {
            credentialDifferences: { google: "differs", "amazon-bedrock": "differs" },
            addressDifferences: {
                anthropic: "absent_on_route",
                "amazon-bedrock": "absent_on_route",
                google: "absent_on_route",
                openai: "differs",
            },
        };
        const moved = { google: "https://gateway.example" };
        expect(unservedByAnswer(both, answer, moved, () => [])()).toEqual({
            ...moved,
            anthropic: UNSTATED_ADDRESS,
            openai: OTHER_THAN_FIRST,
        });
        expect(unservedByAnswer(both, answer, undefined, () => [])()).toBe("unknown");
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
        expect(told(chain("google/gemini-test"), all)).toBeUndefined();
        expect(told(anthropic, all)).not.toContain("OPENAI_API_KEY");

        // Every model of the chain folds, and one other key among them is enough to keep the session from capture.
        const both = chain("anthropic/claude-test", "openai/gpt-test");
        const notice = told(both, all);
        for (const provider of ["anthropic", "openai"]) {
            expect(notice).toContain(
                `so ${provider} models cannot fold history for it, and ${UNSAVED}.`,
            );
        }
        expect(notice?.split(STOP)).toHaveLength(2);

        const noFold = { ...both, compaction: { enabled: false } };
        expect(told(noFold, { openai: "differs" })).toContain(`so ${UNSAVED}.`);
        const noSave = { ...both, memory: { enabled: false } };
        expect(told(noSave, all)).toContain("so anthropic models cannot fold history for it.");
        expect(told({ ...noFold, memory: { enabled: false } }, all)).toBeUndefined();

        // A session that shows no key keeps its capture. The first model of the chain sorts for it.
        const none = { anthropic: "absent_on_route", openai: "absent_on_route" } as const;
        expect(told(both, none)).not.toContain(UNSAVED);
        expect(told(noFold, none)).toContain("so anthropic models cannot sort memories for it.");
        expect(told(noFold, { openai: "absent_on_route" })).toBeUndefined();
    });

    test("each provider counts while no model is named, since what a session leaves waits for one", () => {
        const all = { anthropic: "differs", openai: "differs" } as const;
        const notice = told({}, all);
        for (const name of ["ANTHROPIC_API_KEY", "OPENAI_API_KEY"]) {
            expect(notice).toContain(`than the ${name} of this session, so ${UNSAVED}.`);
        }
        expect(told({ memory: { auto_capture: false } }, all)).toBeUndefined();
        expect(
            told({}, { anthropic: "absent_on_host", openai: "absent_on_route" }),
        ).toBeUndefined();
    });

    test("a model of the statement reading or of the reviewer counts where that is on", () => {
        const models = ["openai/gpt-test", " openai/gpt-test\n"];
        const settings = models.flatMap((model): ((enabled: boolean) => Config)[] => [
            (enabled) => ({ ...anthropic, memory: { statement_reading: { enabled, model } } }),
            (enabled) => ({ ...anthropic, memory_reviewer: { enabled, model } }),
            (enabled) => ({ ...anthropic, memory_reviewer: { enabled, stage1_model: model } }),
            (enabled) => ({ ...anthropic, memory_reviewer: { enabled, classifier: model } }),
        ]);
        for (const config of settings) {
            expect(told(config(true), { openai: "differs" })).toBe(
                "Eidnara's daemon works with other credentials than the OPENAI_API_KEY of this session, " +
                    `so ${UNSAVED}. ${STOP}`,
            );
            expect(told(config(false), { openai: "differs" })).toBeUndefined();
            expect(told(config(true), { openai: "absent_on_route" })).toBeUndefined();
        }
    });

    test("a session that saves nothing by the user's own setting is told what the reviewer goes without", () => {
        const config = (enabled: boolean): Config => ({
            ...anthropic,
            memory: { enabled, auto_capture: false },
            memory_reviewer: { enabled: true },
        });
        const fold = "so anthropic models cannot fold history for it";
        const differs = { anthropic: "differs" } as const;
        expect(told(config(true), differs)).toContain(
            `${fold}, and ${UNREVIEWED}. ${COMPACT} ${STOP}`,
        );
        expect(told(config(false), differs)).toContain(`${fold}. ${COMPACT} ${STOP}`);
        expect(told(config(true), { anthropic: "absent_on_route" })).toContain(
            `${fold}. ${COMPACT} Start`,
        );
    });

    test("Pi's own provider names count in Pi alone, as the daemon reads them", () => {
        const config = chain("openai-codex/gpt-test", "google-antigravity/gemini-test");
        const all = { openai: "differs", google: "differs" } as const;
        expect(told(config, all)).toBeUndefined();
        setHarness("pi");
        expect(told(config, all)).toContain("than the OPENAI_API_KEY");
        expect(told(config, all)).toContain("than the GEMINI_API_KEY");
        const reader = { enabled: true, model: " openai-codex/gpt-test" };
        const read = told({ ...anthropic, memory: { statement_reading: reader } }, all);
        expect(read).toContain("than the OPENAI_API_KEY");
        expect(read).not.toContain("than the GEMINI_API_KEY");
        const blank = {
            ...anthropic,
            memory: { statement_reading: { enabled: true, model: " " } },
        };
        expect(told(blank, all)).toBeUndefined();
    });

    test("one instance speaks once for each provider and daemon", () => {
        const { answered } = credentialNotices();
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
        const { answered, deliver } = credentialNotices();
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
        const { answered, deliver } = credentialNotices();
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
            const { answered, deliver } = credentialNotices();
            answered(anthropic, { anthropic: "differs" }, DAEMON);
            answered(anthropic, differences, daemon);
            deliver(() => {
                throw new Error("nothing waits");
            });
            // No user has seen the notice, so a later answer with the same difference makes it again.
            expect(answered(anthropic, { anthropic: "differs" }, daemon)).toBeDefined();
        }
    });

    test("nothing is told while the daemon has not said its address, and the difference is once it has", () => {
        setHarness("pi");
        const notices = routeNotices();
        const shown: string[] = [];
        const answered = (address: string) => {
            const told = notices.answered(
                chain("amazon-bedrock/m"),
                { credentialDifferences: { "amazon-bedrock": "differs" } },
                DAEMON,
                { "amazon-bedrock": address },
            );
            notices.deliver((text) => shown.push(text) > 0);
            return told;
        };
        expect(answered(NOT_TOLD)).toBeUndefined();
        expect(shown).toEqual([]);
        expect(answered("https://gateway.example")).toContain("to gateway.example, and Eidnara's");
        expect(shown).toHaveLength(1);
    });

    test("what waits goes unshown once the latest route loses nothing by the difference", () => {
        const off = { ...anthropic, compaction: { enabled: false }, memory: { enabled: false } };
        const { answered, deliver } = credentialNotices();
        expect(answered(anthropic, { anthropic: "differs" }, DAEMON)).toBeDefined();
        expect(answered(off, { anthropic: "differs" }, DAEMON)).toBeUndefined();
        deliver(() => {
            throw new Error("nothing waits");
        });
        expect(answered(anthropic, { anthropic: "differs" }, DAEMON)).toBeDefined();
    });
});

describe("the notice of a daemon that has no runner for the harness", () => {
    beforeEach(_resetHarnessForTesting);
    afterEach(_resetHarnessForTesting);

    const { harnesses, harness_runtimes } = productionInputs;
    const OPENCODE = `OpenCode ${harnesses.opencode.version}`;
    const PI_RELEASES = [harnesses.pi, ...harnesses.pi.also_qualified]
        .map(({ version }) => version)
        .sort(Bun.semver.order);
    const NEWEST_PI = PI_RELEASES.at(-1);
    const PI = `Pi ${PI_RELEASES.slice(0, -1).join(", ")} or ${NEWEST_PI} under Node.js ${harness_runtimes.node}`;
    const absent: RouteAnswer = { harnessUnavailable: "descriptor_absent" };
    const of = (config: Config, answer: RouteAnswer, withheld?: Withheld) =>
        routeNotices(withheld).answered(config, answer, DAEMON);

    test("names the releases, what the session goes without, and the steps", () => {
        expect(of(anthropic, absent)).toBe(
            `For its model calls, Eidnara's daemon runs ${OPENCODE} alone and has no copy, ` +
                "so it cannot fold history or sort memories for this session. This installation brings none. " +
                `Install it with \`npm install -g opencode-ai@${harnesses.opencode.version}\`. Then start again. ` +
                "Or let OpenCode compact by itself: set `compaction.enabled` to `false` in eidnara.jsonc " +
                "and run `eidnara doctor --harness opencode --force`, and start again. Run `eidnara doctor` for details.",
        );
        // A later host can have a word of its own for it.
        expect(of(anthropic, { harnessUnavailable: "a_later_word" })).toBe(of(anthropic, absent));
    });

    test("the newest release is the one with the highest version, wherever the lock has it", () => {
        const releases = (version: string, ...others: string[]) =>
            pinnedReleases({
                version,
                also_qualified: others.map((other) => ({ version: other })),
            });
        expect(releases("1.9.0", "1.11.0", "1.10.2")).toEqual(["1.9.0", "1.10.2", "1.11.0"]);
        expect(releases("1.11.0", "1.10.0").at(-1)).toBe("1.11.0");
        expect(pinnedReleases({ version: "1.19.6" })).toEqual(["1.19.6"]);
        expect(anyRelease(["1.19.6"])).toBe("1.19.6");
        expect(anyRelease(["1.9.0", "1.10.2"])).toBe("1.9.0 or 1.10.2");
        expect(anyRelease(["1.9.0", "1.10.2", "1.11.0"])).toBe("1.9.0, 1.10.2 or 1.11.0");
    });

    // README.md states these pins in Pi's row of the table of harnesses and under Install: a pin that moves changes
    // each sentence there.
    test("the daemon's own Pi is 1.10.0, 1.11.0 or 1.12.0 under Node.js 24.24.0", () => {
        expect(PI_RELEASES).toEqual(["1.10.0", "1.11.0", "1.12.0"]);
        expect(harness_runtimes.node).toBe("24.24.0");
    });

    test("a Pi that brings no runner is sent to setup, whatever it is that keeps it from it", () => {
        setHarness("pi");
        const notice = of(anthropic, absent, {
            reason: "Node 24.1.0 is not\u001b[2J the pinned Node",
        });
        expect(notice).toStartWith(
            `For its model calls, Eidnara's daemon runs ${PI} alone and has no copy, so it cannot fold history or sort ` +
                "memories for this session. This installation brings none (Node 24.1.0 is not\\u001b[2J the pinned Node). ",
        );
        const step =
            " Run `eidnara setup --harness pi`, which can fetch both. Then start again. Or let Pi compact by itself: " +
            "set `compaction.enabled` to `false` in eidnara.jsonc, and start again. Run";
        expect(notice).toContain(step);
        const another = { reason: "the installed release is not 1.11.0" };
        for (const withheld of [another, undefined])
            expect(of(anthropic, absent, withheld)).toContain(step);
    });

    test("names what kept the start from bringing the runner, and no install", () => {
        const reasons = {
            harness_copy_unwritable: [
                " This session could not write one. ",
                " Check space and permissions of Eidnara's data directory. Then start again. Or let ",
            ],
            harness_credentials_differ: [
                " This session brings none, since it does not show the credentials that the daemon was started with. ",
                " Set the same credentials in the environment of this session. Then start again. Or let OpenCode ",
            ],
            harness_inputs_differ: [
                " This installation brings none, since it is another build of Eidnara than the daemon's. ",
                " Close every harness and run `eidnara daemon stop`. Then start again. Or let OpenCode compact by itself: ",
            ],
        };
        for (const [reason, [cause, step]] of Object.entries(reasons)) {
            const { answered } = createRouteNotices(
                () => ({ reason: "an install of another release" }),
                () => reason,
            );
            const notice = answered(anthropic, absent, DAEMON);
            expect(notice).toContain(cause as string);
            expect(notice).toContain(step as string);
            expect(notice).toEndWith(", and start again. Run `eidnara doctor` for details.");
            expect(notice).not.toContain("npm install");
            expect(notice).not.toContain("another release");
        }
    });

    test("a daemon that the user's connection file names gets no runner from a start", () => {
        const config = { ...anthropic, host: { connection_file: "/run/eidnara/connection.json" } };
        const notice = of(config, absent, {
            reason: "no reason of this installation counts there",
        });
        expect(notice).toContain(`daemon runs ${OPENCODE} alone and has no copy, so it cannot`);
        expect(notice).toEndWith(
            " Take `host.connection_file` out of your settings, so that OpenCode starts its own daemon. " +
                "Then start again. Or let OpenCode compact by itself: set `compaction.enabled` to `false` in eidnara.jsonc " +
                "and run `eidnara doctor --harness opencode --force`, and start again.",
        );
        expect(notice).not.toContain("this installation");
    });

    test("only what the user has turned on is named, and nothing where that is nothing", () => {
        const noFold = { ...anthropic, compaction: { enabled: false } };
        const noSave = { ...anthropic, memory: { auto_capture: false } };
        expect(of(noFold, absent)).toContain("so it cannot sort memories for this session.");
        expect(of(noFold, absent)).not.toContain("compact by itself");
        expect(of(noSave, absent)).toContain("so it cannot fold history for this session.");
        expect(of({ ...noFold, memory: { auto_capture: false } }, absent)).toBeUndefined();
        expect(of({}, absent)).toBeUndefined();
        expect(of(anthropic, {})).toBeUndefined();
    });

    test("is one text with that of other credentials, which leaves the daemon's calls to it", () => {
        const notice = of(anthropic, {
            ...absent,
            credentialDifferences: { anthropic: "differs" },
        });
        expect(notice).toContain("so it cannot fold history or sort memories for this session.");
        expect(notice).toContain(
            `\`. The daemon also goes by another ANTHROPIC_API_KEY than this session, so ${UNSAVED}. ${STOP} Or let`,
        );
        expect(notice).not.toContain("anthropic models cannot");
        expect(notice?.split(STOP)).toHaveLength(2);
    });

    test("names the key that the calls lack as well, so that both are mended ahead of one start", () => {
        const step = `npm install -g opencode-ai@${harnesses.opencode.version}\`. `;
        const lacking = (answer: Partial<RouteAnswer>, config: Config = anthropic) =>
            of(config, { ...absent, credentialDifferences: {}, ...answer });
        expect(lacking({ keyless: ["anthropic"] })).toContain(
            `${step}Its calls also need a key: set ANTHROPIC_API_KEY where OpenCode starts. ${STOP}`,
        );
        const bedrock = chain("amazon-bedrock/m");
        expect(lacking({ keyless: ["amazon-bedrock"] }, bedrock)).toContain(
            `${step}Its calls also need a key: set AWS credentials where OpenCode starts. ${STOP}`,
        );
        expect(lacking({ credentialDifferences: { anthropic: "absent_on_host" } })).toContain(
            `${step}Its calls also need the ANTHROPIC_API_KEY of this session. ${STOP}`,
        );
        expect(lacking({ credentialDifferences: { anthropic: "absent_on_route" } })).toContain(
            `${step}Set the daemon's ANTHROPIC_API_KEY where OpenCode starts too. ${STOP}`,
        );
        const unstated = {
            credentialDifferences: { anthropic: "absent_on_route" },
            addressDifferences: { anthropic: "absent_on_route" },
        } as const;
        expect(lacking(unstated)).toContain(
            ` where OpenCode starts too: without it ${UNSAVED}. ${STOP}`,
        );
        // Another model of the list is asked behind the first alone, and at another address no key helps.
        expect(lacking({ credentialDifferences: { openai: "absent_on_host" } })).toBe(lacking({}));
        const moved = routeNotices().answered(
            anthropic,
            { ...absent, credentialDifferences: { anthropic: "absent_on_host" } },
            DAEMON,
            { anthropic: "https://gateway.example" },
        );
        expect(moved).toBe(lacking({}));
    });

    test("leaves the key its own notice for the time when the runner has come", () => {
        const { answered, deliver } = routeNotices();
        const shown: string[] = [];
        const show = (notice: string) => shown.push(notice) > 0;
        const lacks = { credentialDifferences: { anthropic: "absent_on_host" } } as const;
        answered(anthropic, absent, DAEMON);
        // The one that waits takes the key along, which the first route did not compare.
        expect(answered(anthropic, { ...absent, ...lacks }, DAEMON)).toContain(
            "also need the ANTHROPIC",
        );
        deliver(show);
        expect(deliver(show)).toBe(false);
        expect(shown).toEqual([expect.stringContaining("also need the ANTHROPIC_API_KEY")]);
        // The next route of a session that has seen it says nothing new.
        expect(answered(anthropic, { ...absent, ...lacks }, DAEMON)).toBeUndefined();
        expect(deliver(show)).toBe(false);
        answered(anthropic, lacks, DAEMON);
        deliver(show);
        expect(shown[1]).toStartWith("Eidnara's daemon was started without the ANTHROPIC_API_KEY");
    });

    test("tells once what a key takes that the daemon would not need for its calls", () => {
        const { answered, deliver } = routeNotices();
        const shown: string[] = [];
        const show = (notice: string) => shown.push(notice) > 0;
        const keyed = (difference: "differs" | "absent_on_host") => ({
            ...absent,
            credentialDifferences: { anthropic: difference },
        });
        answered(anthropic, keyed("absent_on_host"), DAEMON);
        deliver(show);
        expect(shown[0]).not.toContain(UNSAVED);
        // Nobody has told that yet, and the text on the copy has been shown.
        expect(answered(anthropic, keyed("differs"), DAEMON)).toBe(
            `Eidnara's daemon works with other credentials than the ANTHROPIC_API_KEY of this session, so ${UNSAVED}. ${STOP}`,
        );
        const other = routeNotices();
        other.answered(anthropic, keyed("differs"), DAEMON);
        other.deliver(show);
        expect(shown[1]).toContain(` another ANTHROPIC_API_KEY than this session, so ${UNSAVED}. `);
        expect(other.answered(anthropic, keyed("differs"), DAEMON)).toBeUndefined();
        expect(other.deliver(show)).toBe(false);
    });

    test("of a key does not hold back the one on the same provider's gateway in another directory", () => {
        const shownByProcess = new Set<string>();
        const inDirectory = () =>
            createRouteNotices(
                () => undefined,
                () => undefined,
                shownByProcess,
            );
        const answer = { ...absent, credentialDifferences: { anthropic: "differs" } } as const;
        const direct = inDirectory();
        expect(direct.answered(anthropic, answer, DAEMON)).toContain(" another ANTHROPIC_API_KEY ");
        expect(direct.deliver(() => true)).toBe(true);
        const behindGateway = inDirectory();
        const gateway = { anthropic: "https://gateway.example" };
        expect(behindGateway.answered(anthropic, answer, DAEMON, gateway)).toStartWith(
            "Your configuration sends the calls to anthropic to gateway.example, ",
        );
        const shown: string[] = [];
        behindGateway.deliver((notice) => shown.push(notice) > 0);
        expect(shown).toEqual([expect.stringContaining(" to gateway.example, ")]);
    });

    test("goes to the log again where its text has changed while it waits", () => {
        let leftOut: string | undefined;
        const { answered } = createRouteNotices(
            () => undefined,
            () => leftOut,
        );
        expect(answered(anthropic, absent, DAEMON)).toContain("This installation brings none.");
        leftOut = "harness_copy_unwritable";
        expect(answered(anthropic, absent, DAEMON)).toContain("This session could not write one.");
        expect(answered(anthropic, absent, DAEMON)).toBeUndefined();
    });

    test("is given once for a daemon, and not where the runner has come before anybody saw it", () => {
        const { answered, deliver } = routeNotices();
        const shown: string[] = [];
        const show = (notice: string) => shown.push(notice) > 0;
        expect(answered(anthropic, absent, DAEMON)).toBeDefined();
        expect(answered(anthropic, absent, DAEMON)).toBeUndefined();
        expect(answered(anthropic, {}, DAEMON)).toBeUndefined();
        deliver(show);
        expect(shown).toEqual([]);
        expect(answered(anthropic, absent, DAEMON)).toBeDefined();
        deliver(show);
        expect(answered(anthropic, absent, DAEMON)).toBeUndefined();
        deliver(show);
        expect(shown).toHaveLength(1);
        expect(answered(anthropic, absent, Uint8Array.of(9))).toBeDefined();
    });

    test("goes once the latest route wants nothing of the daemon, and takes its part of a credential notice along", () => {
        const off = { ...anthropic, compaction: { enabled: false }, memory: { enabled: false } };
        const { answered, deliver } = routeNotices();
        const shown: string[] = [];
        const show = (notice: string) => shown.push(notice) > 0;
        answered(anthropic, absent, DAEMON);
        expect(answered(off, absent, DAEMON)).toBeUndefined();
        deliver(show);
        expect(shown).toEqual([]);

        // A key that this session does not show costs it the calls of the daemon alone, which makes none here.
        const none = { credentialDifferences: { anthropic: "absent_on_route" } } as const;
        expect(answered(anthropic, none, DAEMON)).toContain("anthropic models cannot fold history");
        answered(anthropic, { ...none, ...absent }, DAEMON);
        deliver(show);
        expect(shown).toEqual([expect.stringContaining("Set the daemon's ANTHROPIC_API_KEY")]);
        expect(shown[0]).not.toContain("anthropic models cannot");
    });
});
