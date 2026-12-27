# pcp-rust

Rust implementation of the PCP protocol, split across two
independent crates:

- `pcp-core/` — protocol core: consensus (Raft), identity, safety,
  transport, networking, plugin system, rate limiting, telemetry, and
  optional Python bindings (`python.rs`).
- `ledger/` (`pcp-ledger`) — CRDT ledger layer: state, sync,
  partitioning, storage, RPC/API surface.

This is a **peer** implementation of the same wire format as
`pcp-python` and `pcp-typescript`, not a binding of either.

## Install

The core crate is published on crates.io as **`physicalcontextprotocol`**
(note: the package name differs from the `pcp-core/` directory name):

```bash
cargo add physicalcontextprotocol
```

The ledger crate is **not** published.

## Status at a glance

| Crate | Builds? | Tests | Supported? |
|---|---|---|---|
| `pcp-core` | yes | **43 pass, 0 fail** | best-effort |
| `pcp-ledger` | yes | **7 pass, 0 fail** | no |

Both crates contain unfinished functionality. In particular, the ledger
does not provide persistent storage.

## pcp-core — builds and tests clean

```bash
cd pcp-core
cargo build --release
cargo test                    # 43 passed; 0 failed
```

### The pyo3 misconfiguration is fixed

Earlier revisions of this README described a build break here, and
other documents in the project repeated it. It no longer applies, and
this section is kept so the stale claims elsewhere can be traced.

`pyo3` used to be a **top-level dependency** carrying
`features = ["extension-module"]`, while `src/lib.rs` gates
`pub mod python;` behind `#[cfg(feature = "python")]` and the features
table declared only `default = ["std"]` and `std = []`. So there was no
`python` feature, `python.rs` (~13 KB) was compiled but never linked
in, and `extension-module` demanded a Python-interpreter link
environment a plain `cargo build` does not have.

`pyo3` is now optional, behind a real feature:

```toml
[dependencies.pyo3]
version = "0.20"
optional = true

[features]
default = ["std"]
std = []
python = ["dep:pyo3", "pyo3/extension-module"]
```

A plain `cargo build` needs no interpreter, and `src/python.rs` only
compiles when a Python-extension build is actually requested. CI
enforces this: the `core-build` job greps `Cargo.toml` and fails if
`pyo3` is ever reintroduced as a non-optional dependency.

`crate-type = ["cdylib", "rlib"]` is fine — the `cdylib` only matters
for the `python` feature, and `rlib` covers every other consumer.

## pcp-ledger — experimental

The ledger builds and its tests pass locally. Its Redis and etcd storage
backends are unimplemented: operations return an `Unsupported` error,
and `LedgerAPI::initialize` rejects either backend's configuration.
The default ledger keeps its state in memory and does not provide
persistence. The in-memory backend's update notifications are also
placeholders. Do not rely on the ledger for durable state.

The ledger CI job is blocking: `cargo build` and `cargo test` (including the
storage-backend rejection tests) must pass on every PR.

## Open structural questions

- **No workspace `Cargo.toml`.** `pcp-core` and `ledger` are two
  independent crates with independent versions and independent
  `Cargo.lock` conventions. Whether they should become members of one
  Cargo workspace is undecided.
- **`Cargo.lock` is committed in `pcp-core` but not in `ledger`.** That
  is the usual convention for library crates, but the asymmetry is
  worth resolving deliberately.
- **No integration test directories** in either crate, only embedded
  `#[cfg(test)]` modules.

## License

Apache 2.0 (see [`LICENSE`](LICENSE)).
