import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";

type RequestOptions = { sendBy: { remainingMs(): number } };

/** The module transport sends daemon requests to `answer`. */
export function daemonBelowTransport(
    answer: (body: { method: string }, options: RequestOptions) => Promise<unknown>,
) {
    const client = {
        isClosed: false,
        closeRoute: async () => {},
        request: (_route: unknown, body: { method: string }, options: RequestOptions) =>
            answer(body, options),
    };
    const transport = HostModuleTransport.prototype as unknown as {
        ensureRoute(sessionId: string, projectRoot: string): Promise<unknown>;
    };
    const { ensureRoute } = transport;
    transport.ensureRoute = async function (
        this: { client: unknown; connectionGeneration: number },
        sessionId: string,
        projectRoot: string,
    ) {
        this.client = client;
        return {
            client,
            route: { channel: 7, epoch: 1 },
            routeKey: `${sessionId}\0${projectRoot}`,
            projectRoot,
            generation: this.connectionGeneration,
        };
    };
    return {
        mockRestore: () => {
            transport.ensureRoute = ensureRoute;
        },
    };
}
