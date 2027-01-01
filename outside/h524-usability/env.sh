# The environment of the walk's own daemon and gateways; each case script sources it.
#   H524_SCRATCH  a directory of your own for the data root and the cases' records (its path at most 60 bytes)
#   H524_PAYLOAD  the payload directory of the build under test; by default the one that `bun run payload:release` makes
S=${H524_SCRATCH:?set H524_SCRATCH to a scratch directory of your own}
contract="$S/c"
pkg=${H524_PAYLOAD:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/packages/host-linux-x64-gnu}
mkdir -p "$S/home/.config" "$contract"
[ -d "$contract/data" ] || mkdir -m 700 "$contract/data"
export HOME="$S/home" XDG_CONFIG_HOME="$S/home/.config" XDG_DATA_HOME="$contract/data"
unset XDG_STATE_HOME XDG_CACHE_HOME XDG_RUNTIME_DIR AWS_PROFILE AWS_REGION AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY AWS_SESSION_TOKEN ANTHROPIC_API_KEY OPENAI_API_KEY
host() { "$pkg/payload/bin/eidnara-host" "$@"; }
digest=$(set -o pipefail; head -c -1 "$pkg/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
