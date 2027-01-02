import { statSync } from "node:fs";
import { loadUserTierConfigDetailed, type UserTierLoad } from "../config";
import { homeFault, leadsNowhere, resolveEidnaraUserConfigPath } from "../config/config-paths";
import {
    emptyChainCause,
    literalChainModel,
    normalizeSummarizerChain,
    SUMMARIZER_DISABLED,
} from "../config/fold-authority";
import { resolveConnectionOrigin } from "./host-lifecycle/ownership";

export interface AskedModelsConfig {
    host?: { connection_file?: string };
    history_summarizer?: unknown;
    memory?: { statement_reading?: { enabled?: boolean; model?: string } };
    memory_reviewer?: {
        enabled?: boolean;
        model?: string;
        stage1_model?: string;
        classifier?: string;
    };
}

/** Whether `history_summarizer.disable` ends each use of a model, also those by a model of their own. */
const asksNobody = (config: { history_summarizer?: unknown }): boolean =>
    emptyChainCause(config.history_summarizer) === SUMMARIZER_DISABLED;

/** The reviewer where the daemon reviews by it. */
export function activeReviewer<Reviewer extends { enabled?: boolean }>(config: {
    history_summarizer?: unknown;
    memory_reviewer?: Reviewer;
}): Reviewer | undefined {
    const reviews = config.memory_reviewer?.enabled && !asksNobody(config);
    return reviews ? config.memory_reviewer : undefined;
}

/**
 * The `provider/model` references that `config` has the daemon ask, as `DaemonConfig::asks_under_other_keys` lists them:
 * the summarizer chain, and those of the statement reading and of the reviewer where these are on, each in the spelling
 * in which the daemon asks for it.
 */
export function askedModels(config: AskedModelsConfig): string[] {
    if (asksNobody(config)) return [];
    const reading = config.memory?.statement_reading;
    const reviewer = activeReviewer(config);
    const written = [
        ...normalizeSummarizerChain(config.history_summarizer),
        reading?.enabled ? reading.model : undefined,
        ...(reviewer ? [reviewer.model, reviewer.stage1_model, reviewer.classifier] : []),
    ];
    return written.flatMap((model) => literalChainModel(model) ?? []);
}

export const userPath = () => (homeFault() ? undefined : resolveEidnaraUserConfigPath());

/**
 * The user's configuration file as it stands: another one has another place, size or time, of its bytes or of any change.
 * One that cannot be reached is no missing file. The start of a harness asks this ahead of the file itself, whose failure has words of its own.
 */
export function userFileMark(): string {
    try {
        const path = userPath();
        if (path === undefined) return "no home";
        const found = statSync(path, { throwIfNoEntry: false });
        if (found) return `${path} ${found.ino} ${found.mtimeMs} ${found.ctimeMs} ${found.size}`;
        // No file is there, or a link to none, which is no missing file.
        if (leadsNowhere(path)) return "leads nowhere";
    } catch {
        return "out of reach";
    }
    return "none";
}

let counted: { mark: string; names: string } & Partial<UserTierLoad> = { mark: "", names: "" };

/**
 * What the user's file has the daemon ask, as it stands: each model that it names, and those of the reviewer by their place,
 * since the daemon derives the one of the first stage where none is named. The daemon goes by these at once, and reviews
 * nothing by one that the file did not name as a route was bound beside another one of its provider, so a route is opened
 * anew behind another list. A file that cannot be read names none.
 */
export function namesInUserFile(): string {
    const mark = userFileMark();
    if (mark === counted.mark) return counted.names;
    const { config, principal, isFleeting, ...more } = loadUserTierConfigDetailed(userPath());
    const names = JSON.stringify([askedModels(config), activeReviewer(config)]);
    // A read that failed gives nothing that stands for as long as the file does.
    const isRead = !isFleeting || principal !== undefined;
    counted = { mark: isRead ? mark : "", names, principal, isFleeting, ...more };
    return names;
}

/**
 * `status`, whose daemon looked at the user's file behind `mark`, or nothing where its word goes by that look and the file
 * is another one now. A daemon that says another word says it by itself.
 */
export function unlessEdited<T extends { capture?: unknown }>(status: T | null, mark?: string) {
    const isOfLook = status?.capture === "on" || status?.capture === "unanswered";
    return isOfLook && mark !== undefined && mark !== userFileMark() ? undefined : status;
}

/** What the last read of the user's file found, which is made again where its mark changed, and at each look while it `isFleeting`. */
export function userFileNow() {
    if (counted.isFleeting) counted.mark = "";
    namesInUserFile();
    return counted;
}

/**
 * The `principal` of the user's file, as a `UserTierLoad` gives it: that of the last read, which is made again where the mark of
 * the file changed, and at each look while it `isFleeting`. No route goes by it.
 */
export function principalInUserFile(): string | null | undefined {
    namesInUserFile();
    if (counted.isFleeting) counted.principal = loadUserTierConfigDetailed(userPath()).principal;
    return counted.principal;
}

/**
 * {@link askedModels} of `config` for as long as the daemon asks these and no other, and `undefined` where it can ask one
 * that is not known here: while no summarizer model is named, where the reviewer derives its small model from the other
 * one, at a daemon that `host.connection_file` names, which has a user file of its own, and once the user's file is another
 * one than `read`, whose models the daemon goes by at once. `read` is {@link userFileMark} from ahead of the read of
 * `config`, so that a save between the two counts.
 */
export function namedForDaemon(
    config: AskedModelsConfig,
    read: string,
): () => readonly string[] | undefined {
    const { host } = config;
    const reviewer = activeReviewer(config);
    const origin = resolveConnectionOrigin({ connectionFile: host?.connection_file });
    const isDerived = reviewer !== undefined && !reviewer.stage1_model?.trim();
    const hasChain = normalizeSummarizerChain(config.history_summarizer).length > 0;
    if (origin !== "managed-default" || isDerived || !hasChain) return () => undefined;
    const named = askedModels(config);
    return () => (userFileMark() === read ? named : undefined);
}
