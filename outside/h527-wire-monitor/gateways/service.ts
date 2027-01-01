// A stand-in for the host's own service of the example `live_question`: one request a connection, a JSON line of
// `ask`, `person` and `key`, answered by one JSON line. Three records that one person may read.
const records = [
  { key: "docs/stair-plan", revision: 3, text: "the stair plan: the lantern hangs by the fourth stair" },
  { key: "docs/crane-log", revision: 7, text: "the crane log for the harbor" },
  { key: "docs/lantern-oil", revision: 1, text: "lantern oil is ordered each month" },
];
const port = Number(process.argv[2] ?? 0);
const server = Bun.listen({
  hostname: "127.0.0.1",
  port,
  socket: {
    data(socket, data) {
      const line = Buffer.from(data).toString("utf8").split("\n")[0];
      let answer: unknown = "denied";
      try {
        const request = JSON.parse(line) as { ask: string; person: string; key: string | null };
        if (request.ask === "access") answer = { given: null };
        else if (request.ask === "records") answer = { given: { records, all: true } };
        else if (request.ask === "record") answer = { given: records.find((one) => one.key === request.key) ?? null };
      } catch {
        answer = "denied";
      }
      socket.write(JSON.stringify(answer) + "\n");
      socket.end();
    },
  },
});
console.log(server.port);
