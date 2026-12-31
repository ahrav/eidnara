import { isCompactionEnabled } from "../config/agent-disable";
import { normalizeSummarizerChain } from "../config/fold-authority";
import { type AskedModelsConfig, activeReviewer, askedModels } from "./asked-models";
import { getHarness, type HarnessId } from "./harness";
import { piModelRefToCanonical } from "./harness-provider-map";
import { MODEL_EXECUTION_PROVIDERS } from "./host-client/credential-fingerprint";
import type { RouteAnswer } from "./host-client/route-answer";
import type {
    AddressDifference,
    CredentialDifference,
    ModelExecutionProvider,
} from "./host-client/types";
import { type ConnectionOrigin, resolveConnectionOrigin } from "./host-lifecycle/ownership";
import { memoryOffSentence } from "./kernel-client/state";
import { memoryAutoCaptureEnabled } from "./memory-capture";
import {
    credentialName,
    keylessCause,
    keylessRemedy,
    type MovedAddresses,
    movedCause,
    movedRemedy,
    NO_KEY,
    NOT_TOLD,
    TYPE_COMPACT,
    UNKNOWN_ADDRESS,
    type UnservedAddresses,
    unservedAddresses,
} from "./moved-address";
import { fitNotice, keepsUpTo, type NoticePart, wholeNotice } from "./notice-limit";
import {
    FOLD_HISTORY,
    runnerNotice,
    STOP_DAEMON,
    STOP_DAEMON_SAYS,
    type Withheld,
} from "./runner-notice";

type NoticeConfig = Parameters<typeof isCompactionEnabled>[0] &
    Parameters<typeof memoryAutoCaptureEnabled>[0] &
    AskedModelsConfig;

/** `eidnara daemon stop` ends the managed daemon and not the daemon that the user's `host.connection_file` names. */
const RESTART_NAMED_DAEMON =
    "Your host.connection_file names that daemon: restart it where it was started, with this " +
    "session's credentials, and start again.";

/** How a session's credential stands to the daemon's for a provider, with the case that neither has one for it. */
type KeyDifference = CredentialDifference | "absent_on_both";
/** The same, with the case that the credential is the daemon's and the address is not. */
type Difference = KeyDifference | "address";

const hostName = (): string => (getHarness() === "pi" ? "Pi" : "OpenCode");

function cause(provider: ModelExecutionProvider, difference: KeyDifference): string {
    const name = credentialName(provider);
    switch (difference) {
        case "absent_on_both":
            return keylessCause(provider, hostName());
        case "differs":
            // Those it was started with, or the first that a session of this harness showed it.
            return `Eidnara's daemon works with other credentials than the ${name} of this session`;
        case "absent_on_host":
            return `Eidnara's daemon was started without the ${name} that this session has`;
        case "absent_on_route":
            return `This session shows no ${name}, which Eidnara's daemon was started with`;
    }
}

function remedy(
    provider: ModelExecutionProvider,
    difference: KeyDifference,
    origin: ConnectionOrigin,
    isFirst: boolean,
): string {
    if (difference === "absent_on_both")
        return keylessRemedy(provider, hostName(), origin !== "managed-default", isFirst);
    if (difference === "absent_on_route")
        return `Start again from an environment that sets the same ${credentialName(provider)}.`;
    return origin === "managed-default" ? STOP_DAEMON : RESTART_NAMED_DAEMON;
}

/** What a session goes without where its harness sends the calls of `provider` to `address`, and what helps. */
function movedNotice(
    provider: ModelExecutionProvider,
    address: string,
    lost: string,
    unfolded: boolean,
    origin: ConnectionOrigin,
): Notice {
    const isPi = getHarness() === "pi";
    const why = movedCause(provider, address);
    return {
        cause:
            unfolded && !isPi
                ? `This session is not compacted where setup turned OpenCode's own compaction off: ${why}, so ${lost}.`
                : `${why.charAt(0).toUpperCase()}${why.slice(1)}, so ${lost}.`,
        ...waysOf(`${movedRemedy(provider, address, isPi, origin !== "managed-default")}.`),
        unfolded,
        isOfInstance: true,
    };
}

/**
 * `provider/model` references, by the provider that the daemon knows. Pi's own provider names are the daemon's in Pi
 * alone.
 */
function providersOf(models: readonly string[]): string[] {
    const canonical = getHarness() === "pi" ? piModelRefToCanonical : (model: string) => model;
    return models.map((model) => canonical(model).split("/", 1)[0] as string);
}

/** What the daemon's own model calls do for a session. */
export function daemonJobs(config: NoticeConfig): string[] {
    const sorts = normalizeSummarizerChain(config.history_summarizer).length > 0;
    return [
        ...(isCompactionEnabled(config) ? [FOLD_HISTORY] : []),
        ...(memoryAutoCaptureEnabled(config) && sorts ? ["sort memories"] : []),
    ];
}

/**
 * What a session goes without where its credentials for `provider` are not the daemon's; `undefined` where that is
 * nothing. Every model of the summarizer chain folds, and the first one sorts. Where neither side has a credential for
 * the first one's provider, the chain ends there, and the session has nothing of either. A session whose credential differs
 * leaves no message to be learned from, since another session's harness could take it: that holds for each provider
 * that the daemon's configuration asks, as `DaemonConfig::asks_under_other_keys` lists them, and for each one while the
 * chain names no model. Where the daemon has none at all, its own calls fail and the session keeps its capture. An
 * `address` that the daemon has a word for withholds as a credential that differs does, beside whichever difference of the
 * credential, but for one that the session does not state of a provider that no setting names. The memory reviewer gets nothing new of such a session either. The text says so only for a user who has capture off. A
 * daemon that has no runner (`runs` is false) makes no call of its own, whatever its credentials are.
 */
function loss(
    config: NoticeConfig,
    provider: ModelExecutionProvider,
    difference: Difference,
    address: AddressDifference | undefined,
    runs: boolean,
): string | undefined {
    const captures = memoryAutoCaptureEnabled(config);
    const chain = providersOf(normalizeSummarizerChain(config.history_summarizer));
    if (difference === "absent_on_both") {
        // What the address takes beside it, as where the provider's own entry in OpenCode's configuration names a library.
        const kept = address && loss(config, provider, "address", address, false);
        const asks = runs && chain[0] === provider;
        const lacks = [
            ...(asks && isCompactionEnabled(config) ? ["gets no summaries"] : []),
            ...(asks && captures && !kept ? ["has no memories sorted"] : []),
        ];
        const first = lacks.length > 0 ? `this session ${lacks.join(" and ")}` : undefined;
        return first && kept ? `${first}, and ${kept}` : (first ?? kept);
    }
    const asked = new Set(providersOf(askedModels(config)));
    const kept =
        (asked.has(provider) && (difference === "differs" || address !== undefined)) ||
        (chain.length === 0 && (difference === "differs" || address === "differs"));
    const reviews = activeReviewer(config) !== undefined && config.memory?.enabled !== false;
    const jobs = [
        ...(runs && isCompactionEnabled(config) && chain.includes(provider) ? [FOLD_HISTORY] : []),
        ...(runs && captures && !kept && chain[0] === provider ? ["sort memories"] : []),
    ];
    const losses = [
        ...(jobs.length > 0 ? [`${provider} models cannot ${jobs.join(" or ")} for it`] : []),
        ...(kept && captures ? ["this session saves no memories by itself"] : []),
        ...(kept && !captures && reviews
            ? ["the memory reviewer gets nothing new of this session"]
            : []),
    ];
    return losses.length > 0 ? losses.join(", and ") : undefined;
}

/** What the daemon's calls lack beside a copy of the harness, for the notice on that copy. `lost` goes also where a copy is there. */
function keyBesideTheCopy(
    provider: ModelExecutionProvider,
    difference: KeyDifference,
    lost: string | undefined,
): string {
    const name = credentialName(provider);
    const so = lost === undefined ? "" : `, so ${lost}`;
    switch (difference) {
        case "absent_on_both":
            return `Its calls also need a key${so}: set ${name} where ${hostName()} starts.`;
        case "differs":
            return `The daemon also goes by ${provider === "amazon-bedrock" ? "other" : "another"} ${name} than this session${so}.`;
        case "absent_on_host":
            return `Its calls also need the ${name} of this session${so}.`;
        case "absent_on_route":
            return `Set the daemon's ${name} where ${hostName()} starts too${lost === undefined ? "" : `: without it ${lost}`}.`;
    }
}

/** How the session whose route got `answer` stands to the daemon for `provider`: by its key first, and else by its address. */
function differenceFor(
    provider: ModelExecutionProvider,
    { credentialDifferences = {}, keyless = [], addressDifferences = {} }: RouteAnswer,
): Difference | undefined {
    if (credentialDifferences[provider]) return credentialDifferences[provider];
    if (keyless.includes(provider)) return "absent_on_both";
    return addressDifferences[provider] && "address";
}

/**
 * {@link differenceFor} the provider of the chain's first model. A refusal of that one ends the chain, also where the daemon
 * has no key: the text goes to no other provider for it.
 */
function firstDifference(chain: readonly string[], answer: RouteAnswer): Difference | undefined {
    const first = MODEL_EXECUTION_PROVIDERS.find((provider) => provider === chain[0]);
    return first && differenceFor(first, answer);
}

/**
 * Whether no summary can come for a session whose route got `answer`: the daemon has no copy of the harness to run, or
 * refuses the first model of the chain for its credential or its address.
 */
export function foldsNothing(config: NoticeConfig, answer: RouteAnswer): boolean {
    const chain = providersOf(normalizeSummarizerChain(config.history_summarizer));
    if (!isCompactionEnabled(config) || chain.length === 0) return false;
    return answer.harnessUnavailable !== undefined || firstDifference(chain, answer) !== undefined;
}

/**
 * What the daemon does not call for the session whose route got `answer`, for the status. It says of the first model's
 * provider what the notice says of it: that neither side has a key ({@link firstDifference}). So the status has it ahead
 * of the first try to summarize. The daemon goes by the user's file at once, and the route can outlast a change of the
 * list. So each read asks `named` (`namedForDaemon`), and says nothing of a key once the list that the daemon asks is not known.
 */
export function unservedByAnswer(
    config: NoticeConfig,
    answer: RouteAnswer,
    addresses: MovedAddresses | undefined,
    named: () => readonly string[] | undefined,
): () => UnservedAddresses {
    const moved = unservedAddresses(addresses, answer.credentialDifferences);
    const chain = providersOf(normalizeSummarizerChain(config.history_summarizer));
    if (moved === UNKNOWN_ADDRESS) return () => moved;
    const unserved = { ...moved };
    for (const provider of MODEL_EXECUTION_PROVIDERS) {
        const word = answer.addressDifferences?.[provider];
        if (word && differenceFor(provider, answer) === "address") unserved[provider] = word;
    }
    const isKeyless =
        isCompactionEnabled(config) &&
        answer.harnessUnavailable === undefined &&
        firstDifference(chain, answer) === "absent_on_both";
    if (!isKeyless) return () => unserved;
    const keyless = { ...unserved, [chain[0] as string]: NO_KEY };
    return () => (named() === undefined ? unserved : keyless);
}

type Subject = ModelExecutionProvider | "runner" | "memory";

interface Notice {
    readonly cause: string;
    /** What stands behind the cause where there is room. */
    readonly why?: string;
    readonly remedy: string;
    /** What the calls lack beside that, and the last step of both. */
    readonly key?: string | undefined;
    readonly end?: string;
    /** Other ways to the same end, and where to look. */
    readonly others?: readonly string[];
    /** Whether nothing folds the session ({@link foldsNothing}), so that it can come to the end of its window. */
    readonly unfolded?: boolean;
    /** What {@link key} stands for, so that no notice of its own comes for it: the provider, and what is lost. */
    readonly keyOf?: string | undefined;
    /** Whether an address decides what it says, which each instance of the plugin has by itself. */
    readonly isOfInstance?: true;
}

/** The rank of a cause and of a step against it. What stands above it can be left out. */
const STEP_RANK = 2;

/** The first way that `remedy` names, and the others to the same end, each of which begins with "Or". */
function waysOf(remedy: string): Pick<Notice, "remedy" | "others"> {
    const [first = "", ...others] = remedy.split(/(?<=\.) (?=Or )/);
    return { remedy: first, others };
}

/**
 * What the notices say, as one text. Where it is too long, the first cause stays and what helps against each.
 */
function noticeParts(notices: Iterable<Notice>): NoticePart[] {
    const all = [...notices];
    const steps = all.flatMap(({ remedy, key, end }) => [
        { text: remedy, rank: 1 },
        ...(key === undefined ? [] : [{ text: key, rank: STEP_RANK }]),
        ...(end === undefined ? [] : [{ text: end, rank: 1 }]),
    ]);
    const said = steps.some(({ text }) => text === STOP_DAEMON) ? STOP_DAEMON_SAYS : [];
    // Pi compacts by itself at the end of the window, unless its user has turned that off.
    const fills = getHarness() !== "pi" && all.some(({ unfolded }) => unfolded);
    return [
        ...all.flatMap(({ cause, why }, at) => [
            { text: cause, rank: at === 0 ? 0 : STEP_RANK },
            ...(why === undefined ? [] : [{ text: why, rank: 4 }]),
        ]),
        ...(fills ? [{ text: TYPE_COMPACT, rank: 3 }] : []),
        ...steps.filter(
            ({ text }, at) =>
                !said.includes(text) && steps.findIndex((step) => step.text === text) === at,
        ),
        ...all.flatMap(({ others = [] }) => others.map((text) => ({ text, rank: 4 }))),
    ];
}

/**
 * Notices about what a session goes without at the daemon that this process is connected to: one for each provider whose
 * credentials or address differ, and one where the daemon has no runner for this harness. Each is given once for a daemon, and one
 * about a provider once for a daemon and a list of summarizer models, since the list decides what is lost. One says which file
 * the daemon reads the memory as off by, in a session whose plugin reads it as on. A notice
 * waits until it has been shown to the user. Until then each answer to a route updates it. An answer of another daemon
 * removes it, and so does one that has no such reason, or by which the session loses nothing. `withheldRunner` says why
 * this process has no runner to offer, where it has none, and `runnerLeftOut` why the daemon took none from its start.
 * Each instance of the plugin has its own notices. The environment is the process's, so what it has to say is given once
 * for all instances that share `shownByProcess`.
 */
export function createRouteNotices(
    withheldRunner: (harness: HarnessId) => Withheld | undefined,
    runnerLeftOut: () => string | undefined = () => undefined,
    shownByProcess = new Set<string>(),
) {
    const shownByInstance = new Set<string>();
    const shownOf = ({ isOfInstance }: Notice) => (isOfInstance ? shownByInstance : shownByProcess);
    const waiting = new Map<Subject, Notice>();
    let daemon = "";
    let list = "";
    const key = (subject: Subject): string =>
        subject === "runner" ? `${daemon}:${subject}` : `${daemon}:${subject}:${list}`;
    /** For a key that was told with the runner's absence, and what is `lost`. Once the runner has come it has a notice of its own. */
    const besideTheRunner = (provider: ModelExecutionProvider, lost: string | undefined) =>
        `${key(provider)}:runner:${lost}`;
    return {
        /**
         * Takes the answer to a route and returns the text of the notices that are new, for the log. An
         * answer without a comparison leaves the waiting notices about that daemon as they are.
         */
        answered(
            config: NoticeConfig,
            answer: RouteAnswer,
            daemonId: Uint8Array | undefined,
            addresses: MovedAddresses = {},
            isOfProject = true,
        ): string | undefined {
            const { credentialDifferences, harnessUnavailable } = answer;
            const answering = Buffer.from(daemonId ?? []).toString("hex");
            if (answering !== daemon) waiting.clear();
            daemon = answering;
            list = normalizeSummarizerChain(config.history_summarizer).join(" ");
            const origin = resolveConnectionOrigin({
                connectionFile: config.host?.connection_file,
            });
            const added: Notice[] = [];
            const wait = (subject: Subject, notice: Notice): void => {
                if (shownOf(notice).has(key(subject))) return;
                const before = waiting.get(subject);
                if (before === undefined || wholeOf([before]) !== wholeOf([notice]))
                    added.push(notice);
                waiting.set(subject, notice);
            };
            const wholeOf = (notices: Notice[]) => wholeNotice(noticeParts(notices));
            const told = () => (added.length === 0 ? undefined : wholeOf(added));
            const jobs = daemonJobs(config);
            const chain = providersOf(normalizeSummarizerChain(config.history_summarizer));
            const lostWithoutRunner = (provider: ModelExecutionProvider, difference: Difference) =>
                loss(config, provider, difference, answer.addressDifferences?.[provider], false);
            /** What the notice on the runner says of a key ({@link Notice.keyOf}). */
            let joined: string | undefined;
            if (harnessUnavailable === undefined || jobs.length === 0) waiting.delete("runner");
            else if (!shownByProcess.has(key("runner"))) {
                const harness = getHarness();
                const leftOut = runnerLeftOut();
                const first = MODEL_EXECUTION_PROVIDERS.find((known) => known === chain[0]);
                const difference = first && differenceFor(first, answer);
                // The one reason names the credentials itself, and at another address no key helps.
                const isKey =
                    leftOut !== "harness_credentials_differ" &&
                    difference !== "address" &&
                    first !== undefined &&
                    addresses[first] === undefined;
                let ofKey: string | undefined;
                if (isKey && difference !== undefined) {
                    const lost = lostWithoutRunner(first, difference);
                    joined = besideTheRunner(first, lost);
                    ofKey = keyBesideTheCopy(first, difference, lost);
                }
                const why = { withheld: withheldRunner(harness), leftOut, key: ofKey };
                wait("runner", { ...runnerNotice(harness, jobs, why, origin), keyOf: joined });
            }
            // A plugin that reads memory as off itself has said so, with its own file. `config` is that of one project.
            const off = config.memory?.enabled === false ? undefined : answer.memoryOff;
            if (off && isOfProject) {
                const remedy = "Change or repair the file, and start a new session.";
                wait("memory", { cause: memoryOffSentence([off]), remedy, isOfInstance: true });
            } else if (isOfProject) waiting.delete("memory");
            if (credentialDifferences === undefined) return told();
            for (const provider of MODEL_EXECUTION_PROVIDERS) {
                const difference = differenceFor(provider, answer);
                if (difference === undefined) {
                    waiting.delete(provider);
                    continue;
                }
                const runs = harnessUnavailable === undefined;
                const word = answer.addressDifferences?.[provider];
                const address = difference === "address" ? word : addresses[provider];
                // What was told of a key says nothing of an address, which has a notice of its own.
                const beside =
                    !runs &&
                    address === undefined &&
                    besideTheRunner(provider, lostWithoutRunner(provider, difference));
                if (beside && (beside === joined || shownByProcess.has(beside))) {
                    waiting.delete(provider);
                    continue;
                }
                const lost = loss(config, provider, difference, word, runs);
                // The next call asks the daemon again, and only its answer says whether the user has anything to do.
                if (lost === undefined || address === NOT_TOLD) {
                    waiting.delete(provider);
                    continue;
                }
                const unfolded = runs && chain.includes(provider) && foldsNothing(config, answer);
                if (address !== undefined) {
                    // Without a model that is asked nothing is summarized or learned from anyhow.
                    const isAsked = providersOf(askedModels(config)).includes(provider);
                    if (!isAsked && addresses[provider]) waiting.delete(provider);
                    else wait(provider, movedNotice(provider, address, lost, unfolded, origin));
                    continue;
                }
                const ofKey = difference as KeyDifference;
                wait(provider, {
                    cause: `${cause(provider, ofKey)}, so ${lost}.`,
                    ...waysOf(remedy(provider, ofKey, origin, provider === chain[0])),
                    unfolded,
                    isOfInstance:
                        lost !== loss(config, provider, difference, undefined, runs) || undefined,
                });
            }
            return told();
        },
        /**
         * Hands the waiting notices to `show` as one text, and answers whether it was shown. One whose cause and steps find no
         * room beside those before it keeps waiting, as all do where `show` answers no, so whoever is answered yes asks once
         * more. What `answered` returned has all of the text.
         */
        deliver(show: (notice: string) => boolean): boolean {
            for (const [subject, notice] of waiting)
                if (shownOf(notice).has(key(subject))) waiting.delete(subject);
            const told: [Subject, Notice][] = [];
            for (const next of waiting) {
                const beside = noticeParts([...told, next].map(([, notice]) => notice));
                if (told.length === 0 || keepsUpTo(beside, STEP_RANK)) told.push(next);
            }
            if (told.length === 0 || !show(fitNotice(noticeParts(told.map(([, of]) => of)))))
                return false;
            for (const [subject, notice] of told) {
                shownOf(notice).add(key(subject));
                if (notice.keyOf !== undefined) shownByProcess.add(notice.keyOf);
                waiting.delete(subject);
            }
            return true;
        },
    };
}
