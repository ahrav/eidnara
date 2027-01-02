import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { isNamedModel } from "../../../crates/host-runtime/assets/pi-model_execution-extension.mjs";

/** The `provider/model` that the runner started a child for. */
export const NAMED_MODEL_ENV = "EIDNARA_PI_NAMED_MODEL";
/** The exit status of a child that Pi gave another model, as of the daemon's own Pi children. */
export const ANOTHER_MODEL_STATUS = 86;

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
