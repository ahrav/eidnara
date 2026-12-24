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
            "The history_summarizer runs in the background and condenses older conversation into\n" +
            "compact summaries, so your context never overflows. It works on one bounded\n" +
            "chunk at a time and runs often — it does NOT need a frontier model. A smaller,\n" +
            "cheaper, faster model (a mini / flash / haiku tier) works well here and keeps\n" +
            "your costs down.",
        pickMessage: "Select a model for the history_summarizer",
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

/** The value of the option to type a model. It is no model id, which holds a slash. */
export const TYPE_A_MODEL = "type-a-model";

/**
 * The list is what the harness reports, and that can be short of a model: a guarded start leaves out
 * what a plugin or a package that is not installed would add. So a model can be typed as well.
 */
export async function pickModel(
    prompts: PromptIO,
    allModels: string[],
    role: ModelRole,
): Promise<string> {
    const copy = ROLE_COPY[role];
    prompts.note(copy.blurb, copy.title);

    const options = modelOptions(allModels);
    if (options.length > 0) {
        options.push({ label: "Another model: type its id", value: TYPE_A_MODEL, pinned: true });
        const picked = await prompts.selectAutocomplete(copy.pickMessage, options, {
            placeholder: copy.placeholder,
        });
        if (picked !== TYPE_A_MODEL) return picked;
    }
    return (
        await prompts.text(`${copy.pickMessage} (type a provider/model id)`, {
            placeholder: "e.g. anthropic/claude-haiku-4-5",
            validate: validateModelId,
        })
    ).trim();
}

/**
 * The models that `harness` lists, or none where the user does not want it started: a start can
 * change files of the harness, so there is none ahead of a yes. Without a list {@link pickModel} asks
 * for the id.
 */
export async function askForModels(
    prompts: PromptIO,
    harness: string,
    changes: string,
    list: () => string[],
): Promise<string[]> {
    prompts.log.message(
        `Setup can start ${harness} for a list of its models. When it starts, ${harness} can ${changes}. Without the list you type the id of a model.`,
    );
    if (!(await prompts.confirm(`Start ${harness} for the list of its models?`, false))) return [];
    const spinner = prompts.spinner();
    spinner.start(`Asking ${harness} for its models`);
    const models = list();
    spinner.stop(
        models.length > 0
            ? `${harness} listed ${models.length} models`
            : `${harness} gave no list of its models`,
    );
    return models;
}
