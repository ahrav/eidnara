# Seat h239's two people, mira and otto. `as mira <command>` runs a command as that person.
# After seat h208's env.sh (origin/eid-outside/eid-1/outside-h208-ergonomics), which follows h206's.
# Each person: a HOME, a configuration home, a Pi agent directory, an install directory and a git configuration of
# their own, the repository's fixture key for Bedrock, a proxy of their own with the seat's certificate, and a tmux
# server on a socket of their own. Both are one operating-system user (uid 1001): the worker gives no second one.
# A temp directory each ($S/t-<who>): the product keeps its plugin logs under $TMPDIR/eidnara-<uid>, which is a directory
# each for two real accounts and would be one for these two under one uid.
# The data home is the person's own (~/.local/share) unless DH_<who> names another (arrangement 2).
# The login's own configuration is not read and not written.
S=/data/tsw/tmp/h239.btWK33
R=/home/tsw/research/outside
port_of() { case "$1" in mira) echo 18391;; otto) echo 18392;; esac; }
dh_of() { local v=DH_$1; echo "${!v:-$S/h/$1/.local/share}"; }
uenv() {
  local who=$1 h=$S/h/$1 p; p=$(port_of "$1")
  echo PATH=/opt/node/line-24/bin:$h/eidnara-install/node_modules/.bin:/home/tsw/.local/bin:/home/tsw/.pi/agent/bin:/usr/local/bin:/usr/bin:/bin
  echo HOME=$h XDG_DATA_HOME=$(dh_of "$who") XDG_CONFIG_HOME=$h/.config XDG_CACHE_HOME=$h/.cache XDG_STATE_HOME=$h/.local/state
  echo PI_CODING_AGENT_DIR=$h/.pi/agent
  echo TERM=xterm-256color LANG=C.UTF-8 SHELL=/bin/bash USER=$who LOGNAME=$who TMPDIR=$S/t-$who
  echo AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY=bedrock/only+e2e/secret AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1
  echo AWS_BEDROCK_FORCE_HTTP1=1
  echo HTTPS_PROXY=http://127.0.0.1:$p https_proxy=http://127.0.0.1:$p HTTP_PROXY=http://127.0.0.1:$p http_proxy=http://127.0.0.1:$p
  echo ALL_PROXY=http://127.0.0.1:$p all_proxy=http://127.0.0.1:$p
  echo NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1
  echo NODE_EXTRA_CA_CERTS=$R/proxy-$who/cert.pem
  echo GIT_CONFIG_GLOBAL=$h/.gitconfig GIT_CONFIG_NOSYSTEM=1
}
as() { local who=$1; shift; env -i $(uenv "$who") "$@"; }
# the same person without the proxy (for `npm install` alone, which asks the registry)
asnet() { local who=$1 h=$S/h/$1; shift; env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin HOME=$h XDG_DATA_HOME=$h/.local/share XDG_CONFIG_HOME=$h/.config XDG_CACHE_HOME=$h/.cache TMPDIR=$S/t-$who "$@"; }
# tmux of that person, on its own socket.
tm() { local who=$1; shift; env -i $(uenv "$who") tmux -L h239$who "$@"; }
# what a pane shows now
shot() { tm "$1" capture-pane -p -t "$2" | sed -e 's/[[:space:]]*$//' | cat -s; }
# the arrangement in force (which data home each person has), written by the seat between arrangements
[ -f $R/rig/arrangement.sh ] && . $R/rig/arrangement.sh
