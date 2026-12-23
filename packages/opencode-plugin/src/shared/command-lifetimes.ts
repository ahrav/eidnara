/**
 * The commands that run now, each under a signal that ends when its session's daemon routes are
 * released. A read or a write that a command starts after that would open a route again, for a
 * session that no longer closes it.
 */
export interface CommandLifetimes {
    /** Runs `command` under a signal of its own, so a later command of the same session is not held back. */
    run<T>(sessionId: string, command: (signal: AbortSignal) => Promise<T>): Promise<T>;
    /** Ends the commands of `sessionId`. Called ahead of the release of its routes. */
    end(sessionId: string): void;
}

export function createCommandLifetimes(): CommandLifetimes {
    const running = new Set<{ sessionId: string; controller: AbortController }>();
    return {
        async run(sessionId, command) {
            const entry = { sessionId, controller: new AbortController() };
            running.add(entry);
            try {
                return await command(entry.controller.signal);
            } finally {
                running.delete(entry);
            }
        },
        end(sessionId) {
            for (const entry of running) {
                if (entry.sessionId === sessionId) entry.controller.abort();
            }
        },
    };
}
