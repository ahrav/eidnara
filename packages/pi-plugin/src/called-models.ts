import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { type AddressSource, listedInPi } from "@eidnara/opencode/shared/provider-address";

type CalledContext = Pick<ExtensionContext, "model" | "modelRegistry">;

/** Pi 1.6.0 and later have models of other types beside those of the chat, under this name. */
interface TypedRegistry {
    getModelsOfType?: (type: "classifier") => readonly unknown[];
}

/**
 * The models whose addresses count for the session of `ctx`: those of Pi's list, its classifiers, and the one that the
 * session holds. The list is read anew when the user opens the choice of models, and the session goes on with the model
 * that it had, at the address that this one had. `ctx` throws once its session was replaced, and nothing is known then.
 */
export function calledModels(ctx: CalledContext): unknown[] {
    const typed = ctx.modelRegistry as TypedRegistry;
    return [
        ...ctx.modelRegistry.getAll(),
        ...(typed.getModelsOfType?.("classifier") ?? []),
        ctx.model,
    ];
}

/**
 * The `listed` of a Pi's address source. A Pi that was started with `--no-extensions` has none: an extension can set where
 * Pi calls a provider, and this Pi does not know what the user's own extensions set.
 */
export function piListing(
    session: () => CalledContext | undefined,
    argv: readonly string[] = process.argv,
): Pick<AddressSource, "listed"> {
    if (argv.includes("--no-extensions") || argv.includes("-ne")) return {};
    return {
        listed: () => {
            const ctx = session();
            return ctx ? listedInPi(calledModels(ctx)) : [];
        },
    };
}
