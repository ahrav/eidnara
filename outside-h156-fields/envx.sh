# The seat's environment with another data root and another install: . envx.sh <data-root-name> <install-name>
. /home/tsw/research/outside/env.sh
export XDG_DATA_HOME=$S/$1
export PATH=$S/bin:$S/$2/node_modules/.bin:/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
