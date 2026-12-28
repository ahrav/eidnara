# The user's environment of seat h197's runs: `u <command>` runs a command as that made-up user.
S=/data/tsw/tmp/h197.rGOd
UENV=(
  PATH=/opt/node/line-24/bin:$S/inst2/node_modules/.bin:/home/tsw/.local/bin:/home/tsw/.pi/agent/bin:/usr/local/bin:/usr/bin:/bin
  HOME=$S/h2 XDG_DATA_HOME=$S/d2 XDG_CONFIG_HOME=$S/h2/.config XDG_CACHE_HOME=$S/h2/.cache XDG_STATE_HOME=$S/h2/.local/state
  PI_CODING_AGENT_DIR=$S/h2/.pi/agent
  TERM=xterm-256color LANG=C.UTF-8 LC_ALL=C.UTF-8 SHELL=/bin/bash USER=tsw LOGNAME=tsw TMPDIR=$S/t2
  AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY=bedrock/only+e2e/secret AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1
  AWS_BEDROCK_FORCE_HTTP1=1
  HTTPS_PROXY=http://127.0.0.1:18197 https_proxy=http://127.0.0.1:18197
  HTTP_PROXY=http://127.0.0.1:18197 http_proxy=http://127.0.0.1:18197
  ALL_PROXY=http://127.0.0.1:18197 all_proxy=http://127.0.0.1:18197
  NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1
  NODE_EXTRA_CA_CERTS=$S/proxy/cert.pem
)
u() { env -i "${UENV[@]}" "$@"; }
# tmux of the seat's own, on its own socket.
tm() { env -i "${UENV[@]}" tmux -L h197b "$@"; }
# what a pane shows now
shot() { tm capture-pane -p -t "$1" | sed -e 's/[[:space:]]*$//' | cat -s; }
