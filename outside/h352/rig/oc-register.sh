#!/bin/bash
# Writes the opencode.json of the OpenCode house (seat h352): the tool mode as a local server, no plugin of Eidnara's.
#   bash oc-register.sh <eidnara-host> <opening chars or 0>
S=/data/tsw/tmp/h352.c4lbc3
bin=$1; opening=$2
if [ "$opening" -gt 0 ]; then extra=", \"EIDNARA_TOOLS_OPENING_CHARS\": \"$opening\"${FROM:+, \"EIDNARA_TOOLS_OPENING_FROM\": \"$FROM\"}"; else extra=''; fi
cat > $S/ocproj/opencode.json <<JSON
{
  "\$schema": "https://opencode.ai/config.json",
  "model": "anthropic/claude-sonnet-4-6",
  "provider": {
    "anthropic": {
      "options": { "baseURL": "http://127.0.0.1:18352/v1", "apiKey": "h352-scripted-only-key-of-no-account" }
    }
  },
  "mcp": {
    "eidnara": {
      "type": "local",
      "command": ["$bin", "gateway", "--tools", "{\"request_id\":\"launch\",\"versions\":[1],\"workspace\":\"ws-1\",\"principal\":\"me\",\"host_session\":\"tools-oc\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"],\"directory\":\"$S/proj\",\"existing_project\":true}"],
      "environment": { "XDG_DATA_HOME": "$S/d", "HOME": "$S/h", "XDG_CONFIG_HOME": "$S/h/.config"$extra },
      "enabled": true
    }
  }
}
JSON
