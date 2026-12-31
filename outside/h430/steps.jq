# Outside seat h430: one short line a step of a case file.
.steps | to_entries[] | .key as $i | .value | to_entries[0] as $s
| if $s.key=="workspace" then "\($i) ws \($s.value.name) dir=\($s.value.directory // "-") proj=\($s.value.existing_project // false)"
  elif $s.key=="put" then "\($i) put \($s.value.memory) in \($s.value.workspace) author=\($s.value.author // "-") own=\($s.value.own // false)"
  elif $s.key=="bind" then "\($i) bind \($s.value.gateway): ws=\($s.value.workspace) p=\($s.value.principal) s=\($s.value.host_session) v=\($s.value.versions|tostring) src=\($s.value.sources|join(",")) -> \($s.value.expect|tostring|.[0:60])"
  elif $s.key=="find" then "\($i) find \($s.value.gateway) [\($s.value.sources|join(","))] handle_of=\($s.value.handle_of // "-") -> count=\($s.value.expect.count // "-") inc=\($s.value.expect.includes // []|join(",")) exc=\($s.value.expect.excludes // []|join(",")) eq=\($s.value.expect.equal_to // "-") refused=\($s.value.expect.refused // "-") src=\([$s.value.expect.sources // [] | .[] | .outcome]|join(","))"
  elif $s.key=="read" then "\($i) read \($s.value.gateway) \($s.value.source) key=\($s.value.key|tostring) handle_of=\($s.value.handle_of // "-") -> \($s.value.expect.outcome // "-") \($s.value.expect.memory // "") eq=\($s.value.expect.equal_to // "-") refused=\($s.value.expect.refused // "-")"
  else "\($i) \($s.key) \($s.value|tostring|.[0:150])" end
