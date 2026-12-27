import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { listedInPi } from "@eidnara/opencode/shared/provider-address";

type CalledContext = Pick<ExtensionContext, "model" | "modelRegistry">;

/** Pi 1.6.0 and later have models of other types beside those of the chat, under this name. */
interface TypedRegistry {
    getModelsOfType?: (type: "classifier") => readonly unknown[];
}

/** What an extension registered in Pi for a provider: a handler of its own for the calls stands in either answer. */
interface RegisteredProviders {
    getRegisteredProviderConfig?: (name: string) => { streamSimple?: unknown } | undefined;
    getRegisteredNativeProvider?: (name: string) => unknown;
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
 * What the `listed` of a Pi's address source answers for the session of `ctx`. A Pi that was started with `--no-extensions`
 * knows no provider's address: an extension can set where Pi calls one, and this Pi did not load the user's own. Nor does
 * a Pi know it of a provider whose calls an extension makes itself.
 */
export function listedForSession(
    ctx: CalledContext | undefined,
    argv: readonly string[] = process.argv,
): ReturnType<typeof listedInPi> {
    const isWithoutExtensions = argv.includes("--no-extensions") || argv.includes("-ne");
    if (!ctx || isWithoutExtensions) return [];
    const registry: RegisteredProviders = ctx.modelRegistry;
    return listedInPi(
        calledModels(ctx),
        (name) =>
            registry.getRegisteredProviderConfig?.(name)?.streamSimple !== undefined ||
            registry.getRegisteredNativeProvider?.(name) !== undefined,
    );
}
