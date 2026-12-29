import { expect, it, spyOn } from "bun:test";
import { HostCallError, HostClient } from "@eidnara/opencode/shared/host-client";
import { ConnectionFileError } from "@eidnara/opencode/shared/host-client/connection-file";
import { DIAL_TRIES, dialDaemon } from "./dial";

const EXPIRED = [
    new HostCallError("not_sent", "shared-memory setup deadline expired", "deadline_expired"),
    new ConnectionFileError("connection file snapshot deadline expired", "deadline_expired"),
];

it("makes a setup again that ran out of its time, up to its bound, and no other one", async () => {
    const connect = spyOn(HostClient, "connect");
    const options = { connectionFile: "/nowhere/host.json" };
    try {
        const client = {} as HostClient;
        for (const error of EXPIRED) connect.mockRejectedValueOnce(error);
        connect.mockResolvedValueOnce(client);
        expect(await dialDaemon(options)).toBe(client);
        expect(connect.mock.calls).toEqual([[options], [options], [options]]);

        connect.mockClear();
        connect.mockRejectedValue(EXPIRED[0] as Error);
        await expect(dialDaemon(options)).rejects.toBe(EXPIRED[0]);
        expect(connect).toHaveBeenCalledTimes(DIAL_TRIES);

        connect.mockClear();
        const refused = new HostCallError("terminal", "refused", "auth_failed");
        connect.mockRejectedValue(refused);
        await expect(dialDaemon(options)).rejects.toBe(refused);
        expect(connect).toHaveBeenCalledTimes(1);
    } finally {
        connect.mockRestore();
    }
});
