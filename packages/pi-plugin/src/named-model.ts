import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { isNamedModel } from "../../../crates/host-runtime/assets/pi-model_execution-extension.mjs";

/** The `provider/model` that the runner started a child for. */
export const NAMED_MODEL_ENV = "EIDNARA_PI_NAMED_MODEL";
/** The exit status of a child that Pi gave another model, as of the daemon's own Pi children. */
export const ANOTHER_MODEL_STATUS = 86;

/**
 * The `provider/id` of the one listed model whose whole title `named` gives, and otherwise `named` as it is. Pi itself
 * takes Claude Opus 5.5 for the title "Claude Opus 5". A model with the id `named` fits too, so a title never hides it.
 */
export function withIdForTitle(
    named: string,
    registry: Pick<ExtensionContext["modelRegistry"], "getAll">,
): string {
    const wanted = named.toLowerCase();
    const [model, another] = registry
        .getAll()
        .filter(({ provider, id, name }) =>
            [id, name].some((text) => `${provider}/${text}`.toLowerCase() === wanted),
        );
    return model && !another ? `${model.provider}/${model.id}` : named;
}

/**
 * Ends the child ahead of a request to another model than the named one: Pi takes a name that it does not know for a
 * pattern, and a model near it. It exits, since Pi sends the request all the same behind a handler that throws.
 */
export function holdToNamedModel(pi: ExtensionAPI): void {
    const named = process.env[NAMED_MODEL_ENV]?.toLowerCase();
    if (named === undefined) return;
    pi.on("before_provider_request", (_event, { model }) => {
        const provider = model?.provider.toLowerCase() ?? "";
        if (model && isNamedModel(named, { provider, id: model.id })) return;
        process.stderr.write(`another model: ${provider}/${model?.id}\n`);
        process.exit(ANOTHER_MODEL_STATUS);
    });
}
