// Outside seat h459: an HTTP server at the service's address.
const server = Bun.serve({ hostname: "127.0.0.1", port: Number(process.argv[2]), fetch: () => new Response(JSON.stringify({ given: null }) + "\n") });
await Bun.write(process.argv[3] ?? "/dev/null", `listening ${server.port}\n`);
