/**
 * `fetch` that asks a server on this machine, and so without a proxy. Bun sends such a request through `HTTP_PROXY` as
 * any other unless `NO_PROXY` names the very address, and a company's proxy reaches no server of ours. The Bun that
 * OpenCode embeds takes `proxy: false` for none; Bun 1.3 does not know the value and asks the proxy all the same.
 *
 * Only for our own server and the OpenCode that this plugin runs in. OpenCode can name itself by whatever address it
 * listens on, so the address does not tell that it is this machine.
 */
export function fetchBesideProxy(url: string, init: RequestInit): Promise<Response> {
    // The types of Bun name an address or nothing here.
    return fetch(url, { ...init, proxy: false } as object as RequestInit);
}
