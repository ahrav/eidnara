# The user's environment of seat h206's runs: `u <command>` runs a command as that user.
# Adapted from seat h198's env.sh (origin/eid-outside/eid-1/outside-h198-usability). One user: a HOME, data home,
# config home and temp dir of its own, the repository's fixture key for Bedrock, the proxy variables and the
# seat's certificate. The login's own configuration is not read and not written.
S=/data/tsw/tmp/h206.cRSP
UENV=(
  PATH=/opt/node/line-24/bin:$S/inst/node_modules/.bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin
  HOME=$S/h XDG_DATA_HOME=$S/d XDG_CONFIG_HOME=$S/h/.config XDG_CACHE_HOME=$S/h/.cache XDG_STATE_HOME=$S/h/.local/state
  PI_CODING_AGENT_DIR=$S/h/.pi/agent
  TERM=xterm-256color LANG=C.UTF-8 SHELL=/bin/bash USER=tsw LOGNAME=tsw TMPDIR=$S/t
  AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY=bedrock/only+e2e/secret AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1
  AWS_BEDROCK_FORCE_HTTP1=1
  HTTPS_PROXY=http://127.0.0.1:18206 https_proxy=http://127.0.0.1:18206
  HTTP_PROXY=http://127.0.0.1:18206 http_proxy=http://127.0.0.1:18206
  ALL_PROXY=http://127.0.0.1:18206 all_proxy=http://127.0.0.1:18206
  NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1
  NODE_EXTRA_CA_CERTS=/home/tsw/research/outside/proxy/cert.pem
  GIT_CONFIG_GLOBAL=$S/h/.gitconfig GIT_CONFIG_NOSYSTEM=1
)
u() { env -i "${UENV[@]}" "$@"; }
# tmux of the seat's own, on its own socket.
tm() { env -i "${UENV[@]}" tmux -L h206 "$@"; }
# what a pane shows now
shot() { tm capture-pane -p -t "$1" | sed -e 's/[[:space:]]*$//' | cat -s; }
