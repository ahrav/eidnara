# Outside seat h430: what one case file holds of people, workspaces, projects, grants and ends.
. as $c
| ([$c.steps[]|select(.bind)|.bind.principal]|unique) as $p
| ([$c.steps[]|select(.workspace)]|length) as $nw
| ([$c.steps[]|select(.workspace and .workspace.existing_project==true)]|length) as $nproj
| ([$c.steps[]|select(.workspace and .workspace.directory)|.workspace.directory]) as $dirs
| ([$c.steps[]|select(.reach)]|length) as $nreach
| ([$c.steps[]|select(.end and .end.source)]|length) as $nendsrc
| ([$c.steps[]|select(.end and (.end.source|not))]|length) as $nendbind
| ([$c.steps[]|select(.put and .put.own==true)]|length) as $nown
| ([$c.steps[]|select(.put and .put.author)|.put.author]|unique|length) as $nauth
| ([$c.steps[]|select(.bind)|.bind.host_session]|unique|length) as $nsess
| ([$c.steps[]|select(.bind)|.bind.versions[]]|unique|map(tostring)|join("+")) as $vers
| ([$c.steps[]|select(.write)]|length) as $nwrite
| ([$c.steps[]|select(.capture)]|length) as $ncap
| "\($d)\t\($f)\t\($p|length)\t\($nw)\t\($nproj)\t\($dirs|length)\t\($dirs|unique|length)\t\($nreach)\t\($nendsrc)\t\($nendbind)\t\($nown)\t\($nauth)\t\($nsess)\t\($vers)\t\($nwrite)\t\($ncap)"
