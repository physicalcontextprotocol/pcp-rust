# Contributing to pcp-rust

Two independent crates: `pcp-core` (protocol core) and `pcp-ledger`
(CRDT ledger layer).

The organization-wide contributor policy lives in
[`physicalcontextprotocol/.github`](https://github.com/physicalcontextprotocol/.github/blob/main/CONTRIBUTING.md).
This file covers what is specific to this repository.

## Running the checks

```bash
cd pcp-core
cargo build --release
cargo test                      # 43 unit tests, all passing
```

The ledger can be checked separately:

```bash
cd ledger
cargo test
```

## pcp-core status

Real code, builds clean, `cargo test` is green. The `pyo3`
misconfiguration that used to break a plain `cargo build` has been
fixed: `pyo3` is now an optional dependency behind a `python` feature, so
`src/python.rs` only compiles when a Python-extension build is actually
requested. (The repository README still describes the old broken state
in places — if you fix that, thank you.)

Note that `crate-type` includes `cdylib` as well as `rlib`. The
`cdylib` is only needed for the `python` feature; `rlib` covers every
other consumer.

## pcp-ledger status

The ledger builds and tests locally, but its CI job remains non-blocking.
Redis and etcd storage are not implemented and return explicit errors.
The default ledger is in-memory only, and in-memory update notifications
are placeholders. Persistent storage and integration tests are open work.

## Open structural question

`pcp-core` and `ledger` are two independent crates with independent
versions and no workspace `Cargo.toml`. Whether they should become
members of one Cargo workspace is still undecided. A PR proposing
either answer — with reasoning — is welcome.
