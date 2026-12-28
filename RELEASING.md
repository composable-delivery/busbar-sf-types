# Releasing busbar-sf-types

A release is made by starting the [Release workflow](.github/workflows/release.yml) by hand, and every step of it runs in GitHub Actions. No publish token is stored: crates.io trusts the workflow ([trusted publishing](#trusted-publishing-on-cratesio)). Do not push a `v*` tag: the workflow creates it, after crates.io has accepted the crate.

A version on crates.io cannot be replaced or deleted, only [yanked](#rollback). Everything the crate ships (code, crate README, rustdoc, licence files) is fixed at publish.

`0.0.x` below is the version being released.

## 1. Prepare the commit

On the branch of the release pull request (or already on `main`):

- [ ] `version` under `[workspace.package]` in `Cargo.toml` is `0.0.x`, and `Cargo.lock` agrees.
- [ ] `CHANGES-0.0.x.md` exists and describes the changes since the last **published** version. The workflow takes the GitHub release notes from it.
- [ ] The install lines in the READMEs and `docs/` name `0.0.x`.
- [ ] `features/`: every `pr: pending` is replaced by its PR number, each `status` is right, and `ruby scripts/check-feature-registry.rb` passes.
- [ ] `docs/reference/stability.md` states what CI proves. Compare its Rust version and platform statements with the jobs of `ci.yml`.
- [ ] The [maintainer settings](#maintainer-settings) are in place.

## 2. Measure, then merge

The benchmark page describes the code of the release, and the release refuses numbers of any other code. So measure last, on the branch of the release pull request:

1. Open the pull request to `main`, and bring `main` into its branch if `main` has moved.
2. The pull request changes `package.json`, so **Update Salesforce Types** runs on it at each push a person makes, and commits to the branch when the live inputs give other types. Such a commit changes what is measured: wait for that run to finish, and pull any commit it made. Then start **Benchmarks** by hand on the branch, with `features` empty:

   ```sh
   gh workflow run bench.yml --ref <branch>
   ```

3. The run measures each part on a runner of its own. When every part succeeds, it commits `benchmarks/results/0.0.x.json` and the benchmark page to the branch, and starts `ci.yml` on the new commit. A run that fails commits nothing; its artifacts hold what it measured.
   GitHub holds the `pull_request` runs of that commit until a maintainer approves them, and the pull request stays blocked meanwhile: the run of `ci.yml` that the workflow started shows on the commit and does not count for the pull request. Press **Approve workflows to run** on the pull request, and wait for `ci-gate`.
4. When the checks pass, merge the pull request **with a merge commit**, so that the measured commit stays in the history of `main`.

The results file records a hash of what was measured: the crate's sources and benches, the manifests, `Cargo.lock`, the toolchain, the fixtures, the benchmark scripts and `bench.yml` ([`measured-inputs.sh`](benchmarks/scripts/measured-inputs.sh)). The commit of the results does not change it. A change to any of those paths does, on the branch or on `main`: start Benchmarks again. To see what the release will say about a checkout:

```sh
node benchmarks/scripts/check-results.mjs
```

If the change is already on `main`, start Benchmarks on `main`: it opens a pull request from `auto-bench/docs` and starts the checks on it. Merge that one, and release its merge commit.

## 3. Rehearse

Note the commit to be released: `git rev-parse origin/main`. Wait for its CI run to pass.

```sh
gh workflow run release.yml --ref main -f version=0.0.x -f dry_run=true
```

The run waits for the reviewer of the `crates.io` environment to approve it, as the real release does.

This checks that the commit is on `main`, that its CI run and every check of that run succeeded, that no `auto-regen/types-…` pull request is open for it (CI on `main` succeeds when regeneration changes the types, and opens one), that the version matches `Cargo.toml` and is neither tagged nor published, that the feature registry holds, and that the [benchmark results](#2-measure-then-merge) of the version were measured by a workflow run on this code. It then runs `cargo deny check`, checks the `full` feature, lists the packaged files, runs `cargo publish --dry-run` and checks the size. Last, the `publish` job gets a token from crates.io by trusted publishing, runs `cargo publish --dry-run` again and drops the token: a rehearsal that passes shows that crates.io accepts this workflow and environment. It publishes nothing. Read the file list in the log, and the size in the run's summary.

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

If `main` has moved since the rehearsal, this releases the newer commit: rehearse that one first. The run waits for the reviewer of the `crates.io` environment to approve it before it publishes. It publishes (without building the package again: `rehearse` did), creates the tag `v0.0.x` and the GitHub release, then reads the version back from crates.io.

If a job fails:

| Failed job | State | Do |
|---|---|---|
| `preflight`, `rehearse` | Nothing happened | Fix on `main`, wait for CI, start a new run. Refused benchmark results: start Benchmarks on `main` (step 2) |
| `publish`, in a rehearsal | Nothing happened | A token was refused: compare the [publisher on crates.io](#trusted-publishing-on-cratesio) with the workflow file and environment |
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

These are organization, repository and crates.io settings. No file in the repository applies them.

### Protect `main` and the release tags (organization rulesets)

Rulesets of the organization protect this repository. Each selects its repositories by a custom property, so the same rulesets serve every repository that is given the values. This repository has `standards-tier` = `pull-request` and `ci-gate` = `required` (Settings, Custom properties).

| Property | Ruleset | What it does |
|---|---|---|
| `standards-tier` = `pull-request` | default branch: no deletion or force-push | Blocks deletion and force pushes of `main` |
| `standards-tier` = `pull-request` | default branch: pull request | Requires a pull request, with no approval. It allows merge commits: a squash or a rebase would leave the measured commit out of the history of `main` |
| `standards-tier` = `pull-request` | release tags: no update or deletion | A `v*` tag is not moved and not deleted. Creation is not restricted: the release workflow creates the tag with `GITHUB_TOKEN`, and would be refused |
| `ci-gate` = `required` | default branch: ci-gate | Requires the check `ci-gate` of a pull request |

No ruleset has a bypass. To merge without the check, an owner of the organization clears `ci-gate` on the repository, and sets it again afterwards.

- `ci-gate` is the last job of `ci.yml`. It waits for every other job of the workflow, among them the two of `deny.yml`, and fails unless each succeeded or was skipped. A job added to `ci.yml` is required once `ci-gate` needs it, and `ci-gate` fails until it does.
- The heap gate of `bench.yml` and the registry check of `update-types.yml` run for a pull request that changes their paths. They are not required.
- For a push or a pull request that a workflow makes with `GITHUB_TOKEN`, GitHub holds the `pull_request` runs until a maintainer approves them (**Approve workflows to run** on the pull request). Only those runs satisfy `ci-gate`. The benchmarks and types-update workflows also start `ci.yml` on the branch they push: that run shows the result on the commit before anyone approves, and does not unblock the pull request. The same holds for an auto-regeneration pull request of `ci.yml`.
- Under Settings, Actions, General, allow GitHub Actions to create and approve pull requests: the workflows open some.

### The `crates.io` environment (Settings, Environments)

- Add a required reviewer. The reviewer approves the `publish` job of every run, rehearsal and release.
- Limit deployment branches to `main`.

### Trusted publishing on crates.io

Once, by an owner of the crate: on crates.io, the crate's Settings, Trusted Publishing, Add, GitHub:

| Field | Value |
|---|---|
| Repository owner | `composable-delivery` |
| Repository name | `busbar-sf-types` |
| Workflow filename | `release.yml` |
| Environment | `crates.io` |

The `publish` job then gets a token that lasts 30 minutes by [`rust-lang/crates-io-auth-action`](https://github.com/rust-lang/crates-io-auth-action), and the action revokes it when the job ends. The repository needs no publish secret. Renaming the workflow file or the environment, or moving the repository, means changing this entry.

After a release has been made this way, tick **Require trusted publishing for all new versions** on the same page: crates.io then refuses a publish with an API token.
