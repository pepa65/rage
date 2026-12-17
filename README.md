# age libraries for Rust

This library-only fork of [rage](https://github.com/str4d/rage) contains
[age](age/README.md) for file encryption and [age-core](age-core/README.md)
for lower-level format and recipient support. The standalone CLI, plugin
authoring crate and benchmark harnesses are excluded. Library support for
external plugins remains optional.

## Use the local checkout

For a sibling project such as `rages`, use this dependency for English
diagnostics, ASCII armor and support for both hybrid and classic recipients.

```toml
[dependencies]
age = { path = "../rage/age", default-features = false, features = ["armor", "legacy"] }
```

Diagnostics are English-only. They use ordinary Rust strings and require
no translation catalog, code generator or Cargo dependency patch.

## Checks

The minimum supported Rust version and pinned toolchain are Rust 1.89.0.

```sh
cargo test --locked --workspace --all-features
cargo test --locked -p age --no-default-features --features armor,legacy
cargo audit --deny warnings
```

The test suite includes format vectors and the age testkit. Fuzz targets
remain in `fuzz/` and `fuzz-afl/`.

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
