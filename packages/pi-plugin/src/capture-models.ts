import type { SessionEntry } from "@earendil-works/pi-coding-agent";
import { isVirtualModel } from "./memory-capture-native";

interface Selection {
    model?: string;
    virtual: boolean;
}

function responseModel(entry: SessionEntry): string | undefined {
    if (entry.type !== "message" || entry.message.role !== "assistant") return undefined;
    const message = entry.message;
    return isVirtualModel(message) ? undefined : `${message.provider}/${message.model}`;
}

/** A physical assistant response updates the branch selection when the active selection is physical or unset. */
function selectionAfter(
    selection: Selection,
    entry: SessionEntry,
    isVirtualChange: (provider: string, modelId: string) => boolean,
): Selection {
    if (entry.type === "model_change")
        return {
            model: `${entry.provider}/${entry.modelId}`,
            virtual: isVirtualChange(entry.provider, entry.modelId),
        };
    const response = responseModel(entry);
    if (response === undefined || selection.virtual) return selection;
    return { model: response, virtual: false };
}

/** `selection` represents the branch selection immediately before `entry`. */
function messageModel(entry: SessionEntry, selection: Selection): string | undefined {
    if (entry.type !== "message") return undefined;
    if (entry.message.role === "assistant") return responseModel(entry);
    return selection.virtual ? undefined : selection.model;
}

/**
 * The map associates the message entry ids of `entries` with physical `provider/id` values: a
 * user message takes the selection in force before it, and an assistant message its own model.
 * `earlier` yields preceding branch entries newest first. `piMessageModels` stops reading
 * `earlier` at the first `model_change`, inclusive.
 */
export function piMessageModels(
    entries: readonly SessionEntry[],
    earlier: Iterable<SessionEntry>,
    isVirtualChange: (provider: string, modelId: string) => boolean,
): Map<string, string> {
    const prefix: SessionEntry[] = [];
    for (const entry of earlier) {
        prefix.push(entry);
        if (entry.type === "model_change") break;
    }
    let selection: Selection = { virtual: false };
    for (const entry of prefix.reverse())
        selection = selectionAfter(selection, entry, isVirtualChange);
    const models = new Map<string, string>();
    for (const entry of entries) {
        const model = messageModel(entry, selection);
        if (model !== undefined) models.set(entry.id, model);
        selection = selectionAfter(selection, entry, isVirtualChange);
    }
    return models;
}
