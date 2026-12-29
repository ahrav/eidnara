// age-holds.ts DATA_ROOT DAYS: in a STOPPED data root, sets every time of the store of sources back by DAYS days:
// `evidence_meta.retain_until` of class `harness_capture` and the expiry of every source hold. No clock is changed.
import { Database } from "bun:sqlite";
import { join } from "node:path";
const [root, days] = [process.argv[2] as string, Number(process.argv[3])];
const shift = days * 24 * 60 * 60 * 1000;
const kernel = new Database(join(root, "eidnara/context/kernel/kernel.sqlite"));
const moved = {
    retain_until: kernel.run(`update evidence_meta set retain_until = retain_until - ${shift} where retention_class = 'harness_capture' and retain_until is not null`).changes,
    pins: kernel.run(`update capture_pins set expires_at = expires_at - ${shift} where expires_at is not null`).changes,
    pin_refs: kernel.run(`update capture_pin_refs set expires_at = expires_at - ${shift} where expires_at is not null`).changes,
};
kernel.exec("pragma wal_checkpoint(truncate)");
kernel.close();
console.log(JSON.stringify(moved));
