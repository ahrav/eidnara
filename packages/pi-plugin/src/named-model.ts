import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { modelRefLookupOrder } from "@eidnara/opencode/shared/harness-provider-map";
import { isNamedModel } from "../../../crates/host-runtime/assets/pi-model_execution-extension.mjs";

/** The model that the runner started a child for, with its provider where the settings name one. */
export const NAMED_MODEL_ENV = "EIDNARA_PI_NAMED_MODEL";
/** The exit status of a child that Pi gave another model, as of the daemon's own Pi children. */
export const ANOTHER_MODEL_STATUS = 86;

/**
 * The `provider/id` of the one listed model whose whole title `named` gives, and otherwise `named` as it is. Pi itself
 * takes Claude Opus 5.5 for the title "Claude Opus 5". A model with the id `named` fits too, so a title never hides it.
 * The provider stays as it is written, and the runner can start the child under its other name. So the lists of both are
 * read, and a title that stands for another id in each stays as it is.
 */
export function withIdForTitle(
    named: string,
    registry: Pick<ExtensionContext["modelRegistry"], "getAll">,
): string {
    const wanted = modelRefLookupOrder(named).map((ref) => ref.toLowerCase());
    const found = registry
        .getAll()
        .flatMap(({ provider, id, name }) =>
            [id, name]
                .filter((text) => wanted.includes(`${provider}/${text}`.toLowerCase()))
                .map((text) => named.slice(0, -text.length) + id),
        );
    const [ref, another] = new Set(found);
    return another === undefined ? (ref ?? named) : named;
}

/**
 * Ends the child ahead of a request to another model than the named one: Pi takes a name that it does not know for a
 * pattern, and a model near it. It exits, since Pi sends the request all the same behind a handler that throws. A name
 * without a provider leaves Pi the provider alone.
 */
export function holdToNamedModel(pi: ExtensionAPI): void {
    const named = process.env[NAMED_MODEL_ENV]?.toLowerCase();
    if (named === undefined) return;
    pi.on("before_provider_request", (_event, ctx) => {
        try {
            const id = ctx.model?.id ?? "";
            const provider = ctx.model?.provider.toLowerCase() ?? "";
            const wanted = named.includes("/") ? named : `${provider}/${named}`;
            if (isNamedModel(wanted, { provider, id })) return;
            process.stderr.write(`another model: ${provider}/${id}\n`);
        } catch {
            // A model that cannot be read is not known to be the named one, and the exit needs no line on stderr.
        }
        process.exit(ANOTHER_MODEL_STATUS);
    });
}
