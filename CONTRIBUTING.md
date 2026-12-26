# Contributing

Issues first: the bug report and feature request forms are the front door, and blank issues are
off so a report lands in a shape somebody can act on. Changes go through pull requests; the
shared workflows of
[`partsfoundry/crate-workflows`](https://github.com/partsfoundry/crate-workflows) are the gate,
and a red job names its own fix.

## Running the gates locally

Run these from the crate root before a push:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo kani
```

`cargo kani` needs Kani; README.md, "Running the proofs", says how to install it.

The rest of the gate includes the
[`standalone` job](https://github.com/partsfoundry/crate-workflows/blob/main/.github/workflows/check.yml),
the [`supply-chain` job](https://github.com/partsfoundry/crate-workflows/blob/main/.github/workflows/check.yml),
the [`coverage` job](https://github.com/partsfoundry/crate-workflows/blob/main/.github/workflows/check.yml),
the [`mutation-diff` job](https://github.com/partsfoundry/crate-workflows/blob/main/.github/workflows/check.yml),
the [`miri build` job](https://github.com/partsfoundry/crate-workflows/blob/main/.github/workflows/check.yml),
the [`falsify` job](https://github.com/partsfoundry/crate-workflows/blob/main/.github/workflows/proofs.yml),
the cross-target `clippy` lint, the
[hold check](https://github.com/partsfoundry/crate-workflows/blob/main/.github/workflows/hold.yml),
and the [labeler](https://github.com/partsfoundry/crate-workflows/blob/main/.github/workflows/label.yml).
The rustdoc check runs
`RUSTDOCFLAGS='-D rustdoc::broken_intra_doc_links -D rustdoc::invalid_html_tags' cargo doc --no-deps`.

## Who contributes

Outside contributions are welcome and are reviewed by what the diff does and what the proofs say.
Contributors may use any tools they like. Whether to say which is up to the author; the project
neither requires nor forbids it.

## What the gates will ask of a change

- The crate stays `no_std`-friendly, dual licensed `MIT OR Apache-2.0`, and free of vocabulary
  from any other tree (the `standalone` job reads for it).
- A proof harness carries a falsification patch, or a reason of at least 200 characters that it
  cannot.
- A dependency new to the graph holds the pull request until a maintainer approves it, and so does a
  breaking change against the last release. The hold check stays red until the maintainer clears
  the hold.
- Standing approval (ruled 2026-11-12 UTC): `libfuzzer-sys` 0.4 is approved in advance as a dependency
  of the unpublished `fuzz/` crate (the cargo-fuzz layout) of any nifeos crate repository, and
  nowhere else. A crate's own `Cargo.toml` never gets it. Its license, `(MIT OR Apache-2.0) AND` the
  National Center for Supercomputing Applications (NCSA) license, needs no `deny.toml` exception
  while `fuzz/` is a workspace of its own, because the supply-chain job reads the crate's manifest only.
