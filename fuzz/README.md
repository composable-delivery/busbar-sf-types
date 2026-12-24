# Fuzz targets

[cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html) targets for the readers of
`busbar-sf-types`. This crate is a workspace of its own and is not published.

| Target | Input | Property |
|---|---|---|
| `document_parse` | text | What `Document::parse` accepts is written back byte for byte. |
| `typed_read` | a document | A typed read of five types; what it reads, it writes to text that reads again. |
| `check_scan` | a document | The checks against a type and `child_components` do not panic; the checks refuse what the tree refuses. |
| `dyn_parse` | a type's name, a line feed, a document | What parses by name writes text that parses again. |
| `canonical` | a document | The canonical form and its digests are deterministic, and exist together. |

No target may panic on any input.

## Run

Fuzzing needs a nightly toolchain and cargo-fuzz:

```sh
rustup toolchain install nightly --profile minimal
cargo install --locked cargo-fuzz
git submodule update --init
./fuzz/seed-corpus.sh
cargo +nightly fuzz run document_parse -- -max_total_time=120 -max_len=65536 -dict=$PWD/fuzz/xml.dict
```

`seed-corpus.sh` copies a small sample of the retrieved fixtures into `fuzz/corpus/`, which git
ignores, as it does `fuzz/artifacts/`.

The workflow `.github/workflows/fuzz.yml` runs every target nightly, and on request.

## A crash

The input is written to `fuzz/artifacts/<target>/`, and a failed run of the workflow uploads it.

```sh
cargo +nightly fuzz run <target> fuzz/artifacts/<target>/<file>   # reproduce
cargo +nightly fuzz tmin <target> fuzz/artifacts/<target>/<file>  # minimise
```

Add the minimised input as a case of a test in `crates/sf-types/tests/`, which runs on the
stable toolchain, then fix the fault.
