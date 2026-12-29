# h292: the listing and the handshake of two tool-mode servers bound to two shelves, compared byte for byte.
. /data/tsw/tmp/h292.ICUZy0/env.sh
ask() {
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"h292","version":"0"}}}' '{"jsonrpc":"2.0","method":"notifications/initialized"}' '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' |
    hostC gateway --tools "{\"request_id\":\"launch\",\"versions\":[1,2],\"workspace\":\"$1\",\"principal\":\"ada\",\"host_session\":\"h292-list-$1\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"]}" 2> "$S/runs/tools-list-$1.stderr"
}
ask org-acme > "$S/runs/tools-list-org-acme.out"
ask team-release-crew > "$S/runs/tools-list-team-release-crew.out"
cmp "$S/runs/tools-list-org-acme.out" "$S/runs/tools-list-team-release-crew.out" && echo "the two servers' handshake and listing are equal byte for byte ($(wc -c < "$S/runs/tools-list-org-acme.out") bytes)"
head -1 "$S/runs/tools-list-org-acme.out" | cut -c1-300
grep -c 'org-acme' "$S/runs/tools-list-org-acme.out"
head -1 "$S/runs/tools-list-org-acme.stderr" | cut -c1-300
