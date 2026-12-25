# Releasing busbar-sf-types

A release is made by starting the [Release workflow](.github/workflows/release.yml) by hand. Do not push a `v*` tag: the workflow creates it, after crates.io has accepted the crate.

A version on crates.io cannot be replaced or deleted, only [yanked](#rollback). Everything the crate ships (code, crate README, rustdoc, licence files) is fixed at publish.

`0.0.x` below is the version being released.

## 1. Prepare the commit

On `main`, through pull requests:

- [ ] `version` under `[workspace.package]` in `Cargo.toml` is `0.0.x`, and `Cargo.lock` agrees.
- [ ] `CHANGES-0.0.x.md` exists and describes the changes since the last **published** version. The workflow takes the GitHub release notes from it.
- [ ] The install lines in the READMEs and `docs/` name `0.0.x`.
- [ ] `features/`: every `pr: pending` is replaced by its PR number, each `status` is right, and `ruby scripts/check-feature-registry.rb` passes.
- [ ] `docs/reference/stability.md` states what CI proves. Compare its Rust version and platform statements with the jobs of `ci.yml`.
- [ ] The [maintainer settings](#maintainer-settings) are in place, and the token has not expired.

## 2. Benchmark run

The benchmark page describes the code of the release, so measure last.

```sh
gh workflow run bench.yml --ref main
```

Leave `features` empty. The run opens or updates a pull request for `docs/reference/benchmarks.md`. That pull request gets no CI by itself (`GITHUB_TOKEN` started it): run `gh workflow run ci.yml --ref <its branch>`, then merge it. After this, change nothing under `crates/sf-types/src`, `crates/sf-types/benches` or in `Cargo.lock`; if you must, measure again.

## 3. Rehearse

Note the commit to be released: `git rev-parse origin/main`. Wait for its CI run to pass.

```sh
gh workflow run release.yml --ref main -f version=0.0.x -f dry_run=true
```

This checks that the commit is on `main`, that its CI run and every check of that run succeeded, that no `auto-regen/types-…` pull request is open for it (CI on `main` succeeds when regeneration changes the types, and opens one), that the version matches `Cargo.toml` and is neither tagged nor published, and that the feature registry holds. It then runs `cargo deny check`, checks the `full` feature, lists the packaged files, runs `cargo publish --dry-run` and checks the size. It publishes nothing. Read the file list in the log, and the size in the run's summary.

What the workflow does not run, on the same commit:

- [ ] The peak memory and the time of the docs.rs build, on nightly, with the features of `[package.metadata.docs.rs]`. CI's `Documentation as docs.rs builds it` job covers that the build succeeds without warnings; this run is for the figures. docs.rs allows 6.4 GB of memory and 15 minutes; record the peak and the time (`/usr/bin/time -l` on macOS, `-v` on Linux).

  ```sh
  features=$(cargo metadata --no-deps --format-version 1 \
    | jq -r '.packages[] | select(.name == "busbar-sf-types") | .metadata.docs.rs.features | join(",")')
  RUSTDOCFLAGS='--cfg docsrs -D warnings' \
    cargo +nightly doc -p busbar-sf-types --no-deps --features "$features"
  ```

- [ ] The breaking changes, against the published version. `--release-type patch` is needed, or every check is skipped. Each finding is covered by the release notes.

  ```sh
  cargo semver-checks -p busbar-sf-types --baseline-version <last published> --release-type patch
  ```

- [ ] The fuzz targets, if `fuzz/` exists: `cargo +nightly fuzz list`, then `cargo +nightly fuzz run <target> -- -max_total_time=600` for each.
- [ ] `busbar-sf-api`, in a scratch copy with its `busbar-sf-types` `rev` set to the commit: `cargo check` and `cargo test` with its typed-metadata features pass, and `cargo tree -i quick-xml` shows one version.

## 4. Publish

```sh
gh workflow run release.yml --ref main -f version=0.0.x -f dry_run=false
```

If `main` has moved since the rehearsal, this releases the newer commit: rehearse that one first. With a required reviewer on the `crates.io` environment, the run waits for approval before it publishes. It publishes, creates the tag `v0.0.x` and the GitHub release, then reads the version back from crates.io.

If a job fails:

| Failed job | State | Do |
|---|---|---|
| `preflight`, `rehearse` | Nothing happened | Fix on `main`, wait for CI, start a new run |
| `publish` | No tag. Check [crates.io](https://crates.io/crates/busbar-sf-types/versions) in case the upload arrived | Not there: fix the cause and start a new run. There: create the release by hand (below) |
| `release` | Published, not tagged | **Re-run failed jobs** on the same run. A new run is refused, because the version is published |
| `verify` | Published and tagged | Usually the index is late: re-run failed jobs |

To create the release by hand, at the published commit:

```sh
gh release create v0.0.x --target <commit> --title v0.0.x --notes-file CHANGES-0.0.x.md
```

GitHub refuses notes over 125,000 characters; cut the file and link it, as the workflow does.

## 5. Verify

- [ ] <https://crates.io/crates/busbar-sf-types> lists `0.0.x` and renders its README.
- [ ] docs.rs has built it: `curl -s https://docs.rs/crate/busbar-sf-types/0.0.x/status.json` says `"doc_status":true`. The build can take some minutes to start. If it failed, read the build log on docs.rs; a fix needs a new version.
- [ ] A new project that depends on `busbar-sf-types = { version = "0.0.x", features = ["apex"] }` runs the README example.
- [ ] The tag and the GitHub release exist, and the release links to `CHANGES-0.0.x.md`.

## 6. Announce and follow up

- [ ] Announce with a link to the GitHub release. Lead with what breaks on upgrade.
- [ ] In `busbar-sf-api`, replace the git `rev` pin with `version = "0.0.x"`.
- [ ] `docs/index.md` names `0.0.x` as the current release. The site follows `main`, so say so there.

## Rollback

**Yank** a release when it does not compile in a supported configuration, loses or changes data without an error, leaks a secret, or ships content that may not be distributed. A smaller defect gets a new version and no yank.

A crate owner on crates.io can yank:

```sh
cargo yank busbar-sf-types@0.0.x          # --undo reverses it
```

A yank stops new resolutions from choosing the version. It deletes nothing, and a `Cargo.lock` that holds the version keeps building with it. So a leaked secret must also be revoked; yanking does not withdraw it.

Then:

1. Fix on `main`, with a test that fails without the fix.
2. Release the next version (0.0.3 after 0.0.2) by the same steps. A version number is never reused, and every 0.0.x is incompatible with the others to Cargo, so users change their requirement to get the fix.
3. Say in the notes of the yanked GitHub release that it is yanked, why, and which version replaces it. Keep its tag.

**0.0.1** is not yanked when 0.0.2 ships: no security or soundness defect is known in it (none was searched for), and a yank would not help its users.

## Maintainer settings

These are repository and crates.io settings. No file in the repository applies them.

### Protect `main` (Settings, Rules, Rulesets)

- Require a pull request, and block force pushes and deletion.
- Require these status checks: every job of `ci.yml` (`Format`, `Regenerate Types (npm + codegen) and enforce clean diff`, `Clippy (-D warnings)`, `Test`, `Fixture tests`, `Documentation`, `Documentation site`, and any added since), `cargo deny check` and `Feature registry`.
- A pull request opened by a workflow with `GITHUB_TOKEN` gets no CI by itself. The types-update workflow starts `ci.yml` and `deny.yml` on its branch; for the others (benchmark page, auto-regeneration) start it with `gh workflow run ci.yml --ref <branch>`. A `cargo deny check` or `Feature registry` that such a branch lacks is started the same way, with `deny.yml`.

### Protect the release tags

A tag ruleset for `v*` that blocks **updates** and **deletions**. Do not restrict creation: the release workflow creates the tag with `GITHUB_TOKEN`, and would be refused.

### The `crates.io` environment (Settings, Environments)

- Add a required reviewer.
- Limit deployment branches to `main`.

### The publish credential

The workflow reads the secret `CARGO_REGISTRY_TOKEN` (an organisation secret shared with this repository). The dry run does not use it, so a rehearsal does not prove that it works.

- Before each release, check on crates.io (Account Settings, API Tokens) that the token has not expired and that its scopes allow `publish-update` for `busbar-sf-types`.
- Or replace it with [trusted publishing](https://crates.io/docs/trusted-publishing), which keeps no long-lived token:
  1. In the crate's settings on crates.io, add a GitHub publisher: owner `composable-delivery`, repository `busbar-sf-types`, workflow `release.yml`, environment `crates.io`.
  2. In the `publish` job, add `permissions: { contents: read, id-token: write }` and a step `uses: rust-lang/crates-io-auth-action@v1` with `id: auth`; set `CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}` on the publish step.
  3. After one release by it, remove the repository's access to the secret.
