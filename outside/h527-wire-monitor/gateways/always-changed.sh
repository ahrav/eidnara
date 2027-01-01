#!/bin/sh
# A scripted gateway for the measurement. It binds every Bind at the first version offered, answers every Find with
# one result of `memory` at revision 1, and answers every Read `changed` at the next revision of the key, for ever.
# UNOFFERED_VERSION=<n> binds every Bind at version n, whatever the Bind offered.
# SERVED_VERSIONS="1 2" refuses with `unsupported_version` a Bind whose first offered version is none of them.
member() { printf '%s\n' "$line" | sed -n "s/.*\"$1\":\"\([^\"]*\)\".*/\1/p"; }
revision=1
while IFS= read -r line; do
  id=$(member request_id)
  case "$line" in
    '{"bind"'*)
      version=$(printf '%s\n' "$line" | sed -n 's/.*"versions":\[\([0-9]*\).*/\1/p')
      served=yes
      if [ -n "${SERVED_VERSIONS:-}" ]; then
        served=no
        for one in $SERVED_VERSIONS; do [ "$one" = "$version" ] && served=yes; done
      fi
      [ -n "${UNOFFERED_VERSION:-}" ] && version=$UNOFFERED_VERSION
      if [ "$served" = no ]; then
        printf '{"request_id":"%s","refusal":"unsupported_version","versions":[%s]}\n' "$id" "$(printf '%s' "$SERVED_VERSIONS" | tr ' ' ',')"
      else
        printf '{"request_id":"%s","version":%s,"handle":"always-changed-handle-0001","capabilities":[{"source":"memory","operations":["find","read"]}],"scope":{"workspace":"%s","principal":"%s"}}\n' "$id" "$version" "$(member workspace)" "$(member principal)"
      fi ;;
    '{"find"'*)
      printf '{"request_id":"%s","results":[{"source":"memory","key":"k-1","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}\n' "$id" ;;
    '{"read"'*)
      revision=$((revision + 1))
      printf '{"request_id":"%s","outcome":"changed","key":"%s","revision":%s}\n' "$id" "$(member key)" "$revision" ;;
    *) printf '{"request_id":"%s","refusal":"malformed_request"}\n' "$id" ;;
  esac
done
