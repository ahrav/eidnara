import type { ExtensionContext } from "@earendil-works/pi-coding-agent";

/** Pi 1.6.0 and later have models of other types beside those of the chat, under this name. */
interface TypedRegistry {
    getModelsOfType?: (type: "classifier") => readonly unknown[];
}

/**
 * The models whose addresses count for the session of `ctx`: those of Pi's list, its classifiers, and the one that the
 * session holds. The list is read anew when the user opens the choice of models, and the session goes on with the model
 * that it had, at the address that this one had. `ctx` throws once its session was replaced, and nothing is known then.
 */
export function calledModels(ctx: Pick<ExtensionContext, "model" | "modelRegistry">): unknown[] {
    const typed = ctx.modelRegistry as TypedRegistry;
    return [
        ...ctx.modelRegistry.getAll(),
        ...(typed.getModelsOfType?.("classifier") ?? []),
        ctx.model,
    ];
}
