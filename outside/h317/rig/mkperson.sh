#!/bin/bash
# Seat h317: a person's machine. A home copied from the base home (the README's install and setup, done once), a data
# root of their own, a checkout of the made-up repository for each harness, and the two registrations: the team's host
# (the seat's teamhost.mjs, which holds the grant) and the product's tool mode bound to the team's workspace.
S=/data/tsw/tmp/h317.Qb7FF2
who=$1
rm -rf "$S/h/$who" "$S/d/$who" "$S/w/$who"
mkdir -p "$S/h/$who" "$S/d/$who" "$S/w/$who"; chmod 700 "$S/d/$who"
cp -a "$S/h/base/.config" "$S/h/base/.pi" "$S/h/$who/"
for h in pi oc; do
  mkdir -p "$S/w/$who/quay-$h" && cd "$S/w/$who/quay-$h" && git init -q -b main . && echo '# quay' > README.md && git add -A && git -c user.name=$who -c user.email=$who@example.invalid commit -qm first
done
bind() { printf '{"request_id":"launch","versions":[1,2],"workspace":"tide","principal":"%s","host_session":"tools-%s-%s","sources":["memory"],"operations":["find","read"]}' "$who" "$who" "$1"; }
jq -n --arg node /opt/node/line-24/bin/node --arg host "$S/rig/teamhost.mjs" --arg gw "/data/tsw/tmp/h317.Qb7FF2/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host" --arg root "$S/d/team" --arg roster "$S/team/roster.json" --arg who "$who" --arg log "$S/team/host-$who-pi.log" --arg bind "$(bind pi)" \
  '{mcpServers:{team:{command:$node,args:[$host],env:{XDG_DATA_HOME:$root,TEAMHOST_GATEWAY:$gw,TEAMHOST_ROSTER:$roster,TEAMHOST_WHO:$who,TEAMHOST_SESSION:($who+"-pi"),TEAMHOST_LOG:$log},exposure:"direct"},tidetool:{command:$gw,args:["gateway","--tools",$bind],env:{XDG_DATA_HOME:$root},exposure:"direct"}}}' > "$S/h/$who/.pi/agent/mcp.json"
jq -n --arg node /opt/node/line-24/bin/node --arg host "$S/rig/teamhost.mjs" --arg gw "/data/tsw/tmp/h317.Qb7FF2/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host" --arg root "$S/d/team" --arg roster "$S/team/roster.json" --arg who "$who" --arg log "$S/team/host-$who-oc.log" --arg bind "$(bind oc)" --arg plugin "file://$S/inst/node_modules/@eidnara/opencode" \
  '{"$schema":"https://opencode.ai/config.json",plugin:[$plugin],compaction:{auto:false,prune:false},mcp:{team:{type:"local",command:[$node,$host],environment:{XDG_DATA_HOME:$root,TEAMHOST_GATEWAY:$gw,TEAMHOST_ROSTER:$roster,TEAMHOST_WHO:$who,TEAMHOST_SESSION:($who+"-oc"),TEAMHOST_LOG:$log},enabled:true},tidetool:{type:"local",command:[$gw,"gateway","--tools",$bind],environment:{XDG_DATA_HOME:$root},enabled:true}}}' > "$S/h/$who/.config/opencode/opencode.jsonc"
echo "made $who"
