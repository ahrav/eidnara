import {
    emptyChainCause,
    normalizeSummarizerChain,
    SUMMARIZER_DISABLED,
} from "@eidnara/opencode/config/fold-authority";
import { piModelRefToCanonical } from "@eidnara/opencode/shared/harness-provider-map";
import { MODEL_EXECUTION_PROVIDERS } from "@eidnara/opencode/shared/host-client/credential-fingerprint";
import type { PromptIO, SelectOption } from "./prompts";

export type ModelRole = "history_summarizer" | "context-researcher";

interface RoleCopy {
    title: string;
    blurb: string;
    pickMessage: string;
    placeholder: string;
}

const ROLE_COPY: Record<ModelRole, RoleCopy> = {
    history_summarizer: {
        title: "HistorySummarizer",
        blurb:
            "The daemon uses this chain to fold history and sort stored statements under its own credentials.\n" +
            "When automatic capture is on, the harness uses the chain to read captured messages and replies\n" +
            "after turns, to keep rules for later sessions. A small, inexpensive model works well here.\n" +
            "A new choice is written to history_summarizer.model.",
        pickMessage: "Select a model for history_summarizer.model",
        placeholder: "type to filter (e.g. haiku, flash, mini)…",
    },
    "context-researcher": {
        title: "ContextResearcher",
        blurb:
            "The context_researcher augments your prompt with relevant project context when you run\n" +
            "/eidnara-aug. Fast models are preferred here.",
        pickMessage: "Select a model for the context_researcher",
        placeholder: "type to filter…",
    },
};

const PI_CAPTURE_COPY =
    "Pi also tries text that is already queued and due when a TUI or RPC session opens, without waiting for it.\n" +
    "For OpenAI capture, Pi uses its ChatGPT login if the model is available there with that login, " +
    "otherwise its OpenAI key where the model is listed; a refused request does not switch accounts.\n" +
    "An Antigravity choice is saved as google/... and needs a Google credential, not an Antigravity login.";

/**
 * Model IDs use `provider/model`, so sorting groups them by provider. */
export function sortModelsForPicker(models: string[]): string[] {
    return [...new Set(models)].sort((a, b) => a.localeCompare(b));
}

export function modelOptions(models: string[]): SelectOption[] {
    return sortModelsForPicker(models).map((model) => ({ label: model, value: model }));
}

/** Matches `MAX_MODEL_FIELD_BYTES` in `crates/host-runtime/src/model_execution/protocol.rs`. */
const MAX_MODEL_SEGMENT_BYTES = 256;

export function validateModelId(value: string): string | undefined {
    const trimmed = value.trim();
    if (trimmed.length === 0) return "A model id is required";
    const slash = trimmed.indexOf("/");
    if (slash <= 0 || slash === trimmed.length - 1 || /[\s\p{Cc}]/u.test(trimmed)) {
        return "Use the canonical provider/model form without spaces or control characters (e.g. anthropic/claude-haiku-4-5)";
    }
    const provider = trimmed.slice(0, slash);
    const model = trimmed.slice(slash + 1);
    if (provider.startsWith("-") || model.startsWith("-")) {
        return "Neither the provider nor the model may start with '-'";
    }
    if (
        Buffer.byteLength(provider, "utf8") > MAX_MODEL_SEGMENT_BYTES ||
        Buffer.byteLength(model, "utf8") > MAX_MODEL_SEGMENT_BYTES
    ) {
        return `The provider and model must each be at most ${MAX_MODEL_SEGMENT_BYTES} bytes`;
    }
    return undefined;
}

/** Whether two references name one model, each in the spelling of any harness. */
export function isSameModel(left: string, right: string): boolean {
    return piModelRefToCanonical(left) === piModelRefToCanonical(right);
}

/**
 * Free-text entry prevents an empty catalog from blocking setup. Enter alone takes `standing`, the model
 * of the user's file, letter for letter: also where the catalog lists another spelling of it, which can be another
 * provider for Pi, and where it is a reference such as `{env:NAME}` that nobody could type as a model.
 */
export async function pickModel(
    prompts: PromptIO,
    allModels: string[],
    role: ModelRole,
    standing?: string,
    /** What the question says of the models behind its own words. */
    clause = "",
): Promise<string> {
    const copy = ROLE_COPY[role];
    prompts.note(copy.blurb, copy.title);
    return askForModel(prompts, allModels, copy, standing, clause);
}

async function askForModel(
    prompts: PromptIO,
    allModels: string[],
    copy: RoleCopy,
    standing?: string,
    clause = "",
): Promise<string> {
    const question = `${copy.pickMessage}${clause}`;
    const options = modelOptions(allModels);
    if (options.length === 0) {
        const typed = await prompts.text(`${question} (type a provider/model id)`, {
            placeholder: "e.g. anthropic/claude-haiku-4-5",
            initialValue: standing,
            validate: (value) => (value === standing ? undefined : validateModelId(value)),
        });
        return typed === standing ? standing : typed.trim();
    }
    if (standing === undefined) {
        return prompts.selectAutocomplete(question, options, {
            placeholder: copy.placeholder,
        });
    }
    if (!options.some((option) => option.value === standing)) {
        options.unshift({ label: standing, value: standing });
    }
    return prompts.selectAutocomplete(question, options, {
        placeholder: copy.placeholder,
        initialValue: standing,
    });
}

function supportedSummarizerModel(model: string): string | undefined {
    const canonical = piModelRefToCanonical(model);
    const supported = MODEL_EXECUTION_PROVIDERS.some((id) => canonical.startsWith(`${id}/`));
    return supported && validateModelId(canonical) === undefined ? canonical : undefined;
}

async function pickSummarizerModel(
    prompts: PromptIO,
    models: readonly string[],
): Promise<string | undefined> {
    const model = await askForModel(
        prompts,
        models.filter((entry) => supportedSummarizerModel(entry) !== undefined),
        ROLE_COPY.history_summarizer,
    );
    const accepted = supportedSummarizerModel(model);
    if (accepted === undefined) {
        prompts.log.error(
            `Choose a provider/model from the daemon's supported summarizer providers (${MODEL_EXECUTION_PROVIDERS.join(", ")}); credentials are still required.`,
        );
    }
    return accepted;
}

/** `keep` leaves every summarizer chain key as found; `remove` deletes all four. */
export type SummarizerChoice =
    | { kind: "model"; model: string }
    | { kind: "keep" }
    | { kind: "remove" };

/**
 * Asks what becomes of the summarizer chain. A chain that stands in the user's file is the first answer,
 * so that a second run of setup by Enter leaves it. `existing` is the `history_summarizer` of that file. `undefined`
 * where the model that was named cannot serve.
 */
export async function pickSummarizer(
    prompts: PromptIO,
    allModels: readonly string[],
    existing: unknown,
    harness: "pi" | "opencode",
): Promise<SummarizerChoice | undefined> {
    const copy = ROLE_COPY.history_summarizer;
    prompts.note(harness === "pi" ? `${copy.blurb}\n\n${PI_CAPTURE_COPY}` : copy.blurb, copy.title);
    const existingChain = normalizeSummarizerChain(existing);
    const cause = emptyChainCause(existing);
    const stands = existingChain.length > 0;
    if (harness === "pi" && !stands) {
        const model = await pickSummarizerModel(prompts, allModels);
        return model === undefined ? undefined : { kind: "model", model };
    }
    const keep: SelectOption = {
        label: stands
            ? `Keep the existing summarizer chain (${existingChain.join(", ")})`
            : `Keep the existing summarizer settings (${cause === SUMMARIZER_DISABLED ? cause : "no model is configured"})`,
        value: "keep",
        recommended: stands,
    };
    const choose: SelectOption = {
        label: "Choose a summarizer model",
        value: "model",
        recommended: !stands,
    };
    const choice = await prompts.selectOne("History summarizer", [
        ...(stands ? [keep, choose] : [choose, keep]),
        ...(harness === "opencode"
            ? [{ label: "No summarizer: remove every summarizer model field", value: "remove" }]
            : []),
    ]);
    if (choice === "keep") return { kind: "keep" };
    if (choice === "remove") return { kind: "remove" };
    const model = await pickSummarizerModel(prompts, allModels);
    if (model === undefined) return undefined;
    prompts.log.success(`HistorySummarizer: ${model}`);
    return { kind: "model", model };
}
