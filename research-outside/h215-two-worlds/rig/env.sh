# Seat h215's two worlds on one worker. `as host <command>` runs a command as the person on the host,
# `as box <command>` as the same person's agent in the second world (the "container").
# After seat h212's env.sh (origin/eid-outside/eid-1/outside-h212-ergonomics), which follows h208's and h206's.
# Each world: a HOME, configuration home, Pi agent directory and temp dir of its own, the repository's fixture key
# for Bedrock, the seat's proxy with the seat's certificate, a tmux server on a socket of its own.
# The data root of a world is BOXDATA or HOSTDATA below; a cell sets BOXDATA before it starts the box.
# The login's own configuration is not read and not written.
S=/data/tsw/tmp/h215b.Sg59lB
R=/home/tsw/research/outside
T=$R/rig/twoworld
PORT=18215
HOSTHOME=$S/o/home/mara
BOXHOME=$S/i/home/dev
HOSTDATA=$HOSTHOME/.local/share
BOXDATA=${BOXDATA:-$BOXHOME/.local/share}
home_of() { case "$1" in host) echo $HOSTHOME;; box) echo $BOXHOME;; esac; }
data_of() { case "$1" in host) echo $HOSTDATA;; box) echo $BOXDATA;; esac; }
repo_of() { case "$1" in host) echo $HOSTHOME/repo;; box) echo $S/i/workspace;; esac; }
uenv() {
  local who=$1 h d; h=$(home_of "$1"); d=$(data_of "$1")
  echo PATH=/opt/node/line-24/bin:$h/eidnara-install/node_modules/.bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin
  echo HOME=$h XDG_DATA_HOME=$d XDG_CONFIG_HOME=$h/.config XDG_CACHE_HOME=$h/.cache XDG_STATE_HOME=$h/.local/state
  echo PI_CODING_AGENT_DIR=$h/.pi/agent
  echo TERM=xterm-256color LANG=C.UTF-8 SHELL=/bin/bash USER=$who LOGNAME=$who TMPDIR=$S/tmp-$who TMUX_TMPDIR=$S/tmux
  echo AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY=bedrock/only+e2e/secret AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1
  echo AWS_BEDROCK_FORCE_HTTP1=1
  echo HTTPS_PROXY=http://127.0.0.1:$PORT https_proxy=http://127.0.0.1:$PORT HTTP_PROXY=http://127.0.0.1:$PORT http_proxy=http://127.0.0.1:$PORT
  echo ALL_PROXY=http://127.0.0.1:$PORT all_proxy=http://127.0.0.1:$PORT
  echo NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1
  echo NODE_EXTRA_CA_CERTS=$R/proxy/cert.pem
  echo GIT_CONFIG_GLOBAL=$h/.gitconfig GIT_CONFIG_NOSYSTEM=1
}
as() { local who=$1; shift; env -i $(uenv "$who") "$@"; }
# tmux of a world, on its own socket. The server is the root of the world: every command of a world is its child.
tm() { local who=$1; shift; env -i $(uenv "$who") tmux -L h215$who "$@"; }
# wstart <who> [twoworld options]: the world's tmux server under the supervisor (paths and processes it cannot see).
wstart() { local who=$1; shift; mkdir -p $S/tmux $S/tmp-$who $S/done $S/cmd; env -i $(uenv "$who") $T "$@" -L $R/runs/tw-$who.log -- tmux -L h215$who new-session -d -s main -x 150 -y 50 -c $(home_of $who); }
# wstartplain <who>: the same world with no supervisor (no hiding), for the control runs.
wstartplain() { local who=$1; mkdir -p $S/tmux $S/tmp-$who $S/done $S/cmd; env -i $(uenv "$who") tmux -L h215$who new-session -d -s main -x 150 -y 50 -c $(home_of $who); }
wstop() { tm "$1" kill-server 2>/dev/null; }
# what a pane shows now
shot() { tm "$1" capture-pane -p -t "$2" | sed -e 's/[[:space:]]*$//' | cat -s; }
# the host's private subtrees that a box does not have when the host's data root alone is mounted in at its own path
HOSTPRIVATE="-H $HOSTHOME/repo -H $HOSTHOME/eidnara-install -H $HOSTHOME/.config -H $HOSTHOME/.pi -H $HOSTHOME/.cache -H $HOSTHOME/.gitconfig -H $HOSTHOME/.local/state -H $HOSTHOME/.npm -H $S/tmp-host"
