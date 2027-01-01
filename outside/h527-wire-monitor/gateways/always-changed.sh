#!/bin/sh
# A scripted gateway for the measurement. It binds every Bind at the first version offered, under a handle of its own
# process, answers every Find with one result of `memory` at revision 1, answers every Read `changed` at the next
# revision of the key, for ever, every `reach` `reached` and every `write` `written`.
# UNOFFERED_VERSION=<n> binds every Bind at version n, whatever the Bind offered.
# SERVED_VERSIONS="1 2" refuses with `unsupported_version` a Bind whose first offered version is none of them.
# READ_ANSWER=denied answers every Read `denied`.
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
        printf '{"request_id":"%s","version":%s,"handle":"always-changed-handle-%s","capabilities":[{"source":"memory","operations":["find","read","write"]}],"scope":{"workspace":"%s","principal":"%s"}}\n' "$id" "$version" "$$" "$(member workspace)" "$(member principal)"
      fi ;;
    '{"find"'*)
      printf '{"request_id":"%s","results":[{"source":"memory","key":"k-1","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}\n' "$id" ;;
    '{"read"'*)
      if [ "${READ_ANSWER:-}" = denied ]; then
        printf '{"request_id":"%s","outcome":"denied"}\n' "$id"
      else
        revision=$((revision + 1))
        printf '{"request_id":"%s","outcome":"changed","key":"%s","revision":%s}\n' "$id" "$(member key)" "$revision"
      fi ;;
    '{"reach"'*) printf '{"request_id":"%s","outcome":"reached"}\n' "$id" ;;
    '{"write"'*) printf '{"request_id":"%s","outcome":"written","key":"k-9","revision":1}\n' "$id" ;;
    *) printf '{"request_id":"%s","refusal":"malformed_request"}\n' "$id" ;;
  esac
done
