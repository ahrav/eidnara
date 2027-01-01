// Outside seat h572: Bind's answer to a Bind that lists the prototype's word, as the build under test gives it.
import { Gateway, endDaemon, startedDaemon, buildOf } from "./rig";
const root = await startedDaemon(`bind-${process.pid}`);
try {
    const gateway = new Gateway(root);
    const answer = await gateway.bind("ws-bind", "alice", ["find", "read", "write", "watch"]);
    console.log(JSON.stringify({ build: buildOf().sha256.slice(0, 12), answer }));
    await gateway.close();
} finally {
    endDaemon(root);
}
