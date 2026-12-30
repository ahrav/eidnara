OUTSIDE use: a run of record names a commit that its fixture was not built at, and no line says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**What I saw.** The README asks of the operator: "Ahead of a run of record, build the release `direct_host_fixture` at the commit that the manifest will name." The command builds `eval_runner`, the two plugin bundles and the isolation target itself at every start, and takes the fixture (and the payload) as it finds them. An operator who pulls or commits and starts the run again gets a run of record, status 0 and a gate object, whose manifest names the new commit and the old binary. The manifest's two members look as they should, each for itself; nothing ties them.

**The run that shows it.** Clone at `bd29b007b` (the head of pull request #2366), the fixture built there (sha256 `cff313cf...`), my own workflow, the scripted model, stand-ins for the sandbox on this worker (see `OUTSIDE-use-no-sandbox-on-worker`). Then one empty commit in the seat's scratch clone alone, and the run again with `--kind development --means none`:

```
$ git commit --allow-empty -m "h304: an empty commit behind the build of the fixture, in the seat's scratch clone alone"
new HEAD 538cba2d9ecece13f952781cda0b537aebe40c3e
$ bun <wrapper> ... --kind development --payload-manifest .../payload-manifest.json --means none --out .../h/runs/g01
{"gate":{"path":".../h/runs/g01/report/gate.json","sha256":"4904933d4c3b4cce6dd6327975d213e167db9042f680dd88084e517d81008876"},"report":{...}}
(status 0, 39 s; log g01-commit-behind-fixture)
$ jq -c '{checkout, build}' .../h/runs/g01/records/manifest.json
{"checkout":{"commit":"538cba2d9ecece13f952781cda0b537aebe40c3e","clean":true},"build":{"kind":"present","sha256":"cff313cfbe6c329098ffe5c37a4ea38dee5f45d18728e6eeae276a0ef6702ce9"}}
$ sha256sum target/release/examples/direct_host_fixture
cff313cfbe6c329098ffe5c37a4ea38dee5f45d18728e6eeae276a0ef6702ce9
```

The commit was empty, so here the binary is in truth the one that the new commit would build. The run shows that the command cannot tell: a commit that changes the daemon gives the same two lines.

**Where it stands.** `run` in `packages/e2e-tests/scripts/eval-compare.ts`: `if (!isExecutableFile(fixtureBin)) fail(...)` is the one check of the fixture, `buildDaemonExample(EVAL_RUNNER)` builds the runner, and `checkoutOf(repo)` reads the commit. The digests of the binaries are compared with themselves at the run's end ("a binary changed while the run was made"), not with the checkout.

**What I would change.** For the default `--fixture-bin` the command runs the README's own build line ahead of the run, as it does for `eval_runner`: `cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release` ends in 0.27 s here where the binary is fresh, and builds where it is not (a second build of the same sources, 75 s, gave the same sha256 `cff313cf...`, so the digest does follow the sources). The payload is the same case, one step further (`bun run payload:dev` took 8 s here). Where a path is given by `--fixture-bin`, the report should say that the build is the operator's word.

**Seen again at the pull request's newer head `323874e21`** (log r19): one empty commit `1ce926d7...` in the scratch clone, the run again, status 0 in 39 s with a gate object, and the manifest reads `{"checkout":{"commit":"1ce926d7f0e5df01f01f0e7e881c3510986cbeb8","clean":true},"build":{"kind":"present","sha256":"cff313cfbe6c329098ffe5c37a4ea38dee5f45d18728e6eeae276a0ef6702ce9"}}`.
