// Seat h714: two faults in one Find, in two members, and which of the two the gateway's log names.
// T is a value of another type, which the decode finds; R is a value past its bound, which the ranges step finds.
// Each pair is written in two member orders: the contract's table order and the order of the names.
const members: Record<string, { good: string; T: string; R: string }> = {
  handle: { good: '"h"', T: "7", R: '""' },
  query: { good: '"harbor"', T: "7", R: JSON.stringify("a".repeat(4097)) },
  sources: { good: '["memory"]', T: "7", R: "[]" },
  limit: { good: "1", T: '"1"', R: "33" },
  deadline_ms: { good: "5000", T: '"5"', R: "5001" },
};
const orders = {
  table: ["request_id", "handle", "query", "sources", "limit", "deadline_ms"],
  names: ["deadline_ms", "handle", "limit", "query", "request_id", "sources"],
};
let n = 0;
const out: string[] = [];
for (const [order, names] of Object.entries(orders)) {
  const faulty = names.filter((name) => name in members);
  for (let i = 0; i < faulty.length; i++) {
    for (let j = i + 1; j < faulty.length; j++) {
      for (const kinds of ["TT", "TR", "RT", "RR"]) {
        const id = `p${String(++n).padStart(3, "0")}`;
        const value = (name: string) =>
          name === "request_id" ? `"${id}"` : name === faulty[i] ? members[name][kinds[0] as "T" | "R"] : name === faulty[j] ? members[name][kinds[1] as "T" | "R"] : members[name].good;
        const line = `{"find":{${names.map((name) => `"${name}":${value(name)}`).join(",")}}}`;
        out.push(JSON.stringify({ id, order, first: faulty[i], second: faulty[j], kinds, line }));
      }
    }
  }
}
console.log(out.join("\n"));
