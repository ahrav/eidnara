/**
 * Fixtures for tests that drive the OpenCode server factory in `src/index.ts`.
 */

export type PluginServer = (ctx: unknown) => Promise<Record<string, unknown>>;

let importCounter = 0;

/** Each call gets fresh module-scoped state for `src/index.ts`. */
export async function freshPluginServer(): Promise<PluginServer> {
    const module = (await import(`../index.ts?fresh=${importCounter++}`)) as {
        default: { server: PluginServer };
    };
    return module.default.server;
}

export async function disposeInstance(
    hooks: Record<string, unknown>,
    directory: string,
): Promise<void> {
    const event = hooks.event as (input: { event: unknown }) => Promise<void>;
    await event({ event: { type: "server.instance.disposed", properties: { directory } } });
}

export const HOST_CONFIG_ENV = [
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "EIDNARA_MODEL_EXECUTION_CHILD",
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_DIR",
    "OPENCODE_CONFIG_CONTENT",
    "OPENCODE_DISABLE_PROJECT_CONFIG",
    "OPENCODE_DISABLE_AUTOCOMPACT",
    "OPENCODE_DISABLE_PRUNE",
] as const;

export function isolateEnv(names: readonly string[]): () => void {
    const saved = names.map((name) => [name, process.env[name]] as const);
    for (const name of names) delete process.env[name];
    return () => {
        for (const [name, value] of saved) {
            if (value === undefined) delete process.env[name];
            else process.env[name] = value;
        }
    };
}
