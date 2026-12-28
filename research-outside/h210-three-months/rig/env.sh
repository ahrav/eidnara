# The user's environment of seat h210's runs. `u <command>` runs a command as that user on the real clock;
# `up <command>` runs it under the seat's clock (rig/clock.so reads rig/clock-offset). After seat h206's env.sh.
# One user: a HOME, data home, config home and temp dir of its own, the repository's fixture key for Bedrock,
# the proxy variables and the seat's certificate. The login's own configuration is not read and not written.
S=/data/tsw/tmp/h210.VqGLvf
UENV=(
  PATH=/opt/node/line-24/bin:$S/inst/node_modules/.bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin
  HOME=$S/h XDG_DATA_HOME=$S/d XDG_CONFIG_HOME=$S/h/.config XDG_CACHE_HOME=$S/h/.cache XDG_STATE_HOME=$S/h/.local/state
  PI_CODING_AGENT_DIR=$S/h/.pi/agent
  TERM=xterm-256color LANG=C.UTF-8 SHELL=/bin/bash USER=tsw LOGNAME=tsw TMPDIR=$S/t
  AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY=bedrock/only+e2e/secret AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1
  AWS_BEDROCK_FORCE_HTTP1=1
  HTTPS_PROXY=http://127.0.0.1:18210 https_proxy=http://127.0.0.1:18210
  HTTP_PROXY=http://127.0.0.1:18210 http_proxy=http://127.0.0.1:18210
  ALL_PROXY=http://127.0.0.1:18210 all_proxy=http://127.0.0.1:18210
  NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1
  NODE_EXTRA_CA_CERTS=$S/proxy/cert.pem
  GIT_CONFIG_GLOBAL=$S/h/.gitconfig GIT_CONFIG_NOSYSTEM=1
)
PAST=(LD_PRELOAD=$S/rig/clock.so H210_CLOCK_FILE=$S/rig/clock-offset)
u() { env -i "${UENV[@]}" "$@"; }
up() { env -i "${UENV[@]}" "${PAST[@]}" "$@"; }
# tmux servers of the seat's own: `tm` on the real clock (socket h210), `tmp` under the seat's clock (socket h210p).
tm() { env -i "${UENV[@]}" tmux -L h210 "$@"; }
tmp() { env -i "${UENV[@]}" "${PAST[@]}" tmux -L h210p "$@"; }
# the day the seat's clock reads: day <days back>
day() { echo $(( -86400 * $1 )) > $S/rig/clock-offset; sleep 1.2; up date -u '+clock reads %F %T UTC'; }
