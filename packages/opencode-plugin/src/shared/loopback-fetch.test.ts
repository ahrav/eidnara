import { expect, it, spyOn } from "bun:test";
import { fetchBesideProxy } from "./loopback-fetch";

// Bun 1.3 asks the proxy whatever the option says, so what it does is shown in the Bun of OpenCode:
// packages/e2e-tests/tests/opencode-sidebar-proxy.test.ts.
it("a request to a server on this machine asks for no proxy", async () => {
    const url = "http://workstation.example:4096/health";
    const fetchSpy = spyOn(globalThis, "fetch").mockResolvedValue(new Response());
    try {
        await fetchBesideProxy(url, { method: "DELETE" });
        expect(fetchSpy.mock.calls).toEqual([[url, { method: "DELETE", proxy: false } as object]]);
    } finally {
        fetchSpy.mockRestore();
    }
});
