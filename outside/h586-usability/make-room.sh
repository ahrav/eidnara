#!/bin/bash
# make-room.sh ROOM REPO : the room of the walk, once. ROOM is a new directory of your own (84 bytes or fewer in its
# path, since a daemon's data root lies below it); REPO is a checkout whose tarballs were built by the README's Install
# block into ROOM/dist-tarballs (five files). It installs the tarballs by the README's package.json, installs Pi 1.10.0
# from npm into ROOM/pi-global, and walks the README's setup for Pi and for OpenCode 1.19.6 (on PATH) at a pty, with the
# summarizer named and each other question at its default. The model is the scripted peer's: the AWS values below are
# the made-up ones of packages/e2e-tests/src/bedrock-peer/scenario.ts and open nothing.
set -eu
ROOM=$1
HERE=$(cd "$(dirname "$0")" && pwd)
MODEL=us.anthropic.claude-haiku-4-5-20251001-v1:0
test -f "$ROOM/dist-tarballs/eidnara-cli-0.1.0.tgz"
mkdir -p "$ROOM/install" "$ROOM/t" "$ROOM/runlogs"
sed "s|T/|$ROOM/dist-tarballs/|g" "$HERE/install-package.json" > "$ROOM/install/package.json"
(cd "$ROOM/install" && npm install)
npm install --global --no-audit --no-fund --prefix "$ROOM/pi-global" @earendil-works/pi-coding-agent@1.10.0
T=$ROOM/tmpl
mkdir -p "$T/config/opencode" "$T/data" "$T/cache" "$T/.pi/agent" "$T/work"
chmod 700 "$T/data"
git init -q "$T/work"
cat > "$T/config/opencode/opencode.json" <<JSON
{
  "\$schema": "https://opencode.ai/config.json",
  "autoupdate": false,
  "model": "amazon-bedrock/$MODEL",
  "provider": {
    "amazon-bedrock": {
      "options": { "region": "us-east-1" },
      "models": { "$MODEL": { "limit": { "context": 30000, "output": 8192 } } }
    }
  }
}
JSON
cat > "$T/.pi/agent/models.json" <<JSON
{
  "providers": {
    "amazon-bedrock": {
      "modelOverrides": { "$MODEL": { "contextWindow": 30000, "maxTokens": 8192, "reasoning": false } }
    }
  }
}
JSON
export HOME=$T XDG_CONFIG_HOME=$T/config XDG_DATA_HOME=$T/data XDG_CACHE_HOME=$T/cache PI_CODING_AGENT_DIR=$T/.pi/agent
export PATH=$ROOM/install/node_modules/.bin:$ROOM/pi-global/bin:$PATH PI_OFFLINE=1 PI_SKIP_VERSION_CHECK=1
export AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY='bedrock/only+e2e/secret' AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1
cd "$T/work"
pi install "$ROOM/install/node_modules/@eidnara/pi"
eidnara doctor --harness pi --force
# Yes; down to "Choose a summarizer model"; the model's name typed into the search; Enter; pasted blocks: No; researcher: No.
"$HERE/ptyrun.sh" "$T/setup-pi.typescript" "eidnara setup --harness pi" '\r' '\033[B' '\r' 'us.anthropic.claude-haiku-4-5' '\r' '\r' '\r' '\r' | tail -n 12
# Keep the summarizer; researcher: No; conflict fixes: Yes.
"$HERE/ptyrun.sh" "$T/setup-opencode.typescript" "eidnara setup --harness opencode" '\r' '\r' '\r' '\r' '\r' | tail -n 12
# A cell's room lies beside the template, so Pi's own relative entry for the package holds there too.
echo "room made: $ROOM"
