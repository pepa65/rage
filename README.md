# age Rust library

This fork of [rage](https://github.com/str4d/rage) builds one Rust library,
`age`. The former `age-core` types live under `age::core`, including
`age::core::format::{FileKey, Stanza}` for custom recipients.
The `age::secrecy` re-export remains available.

## Use the local checkout

For a sibling project such as `rages`, use this dependency for English
diagnostics, ASCII armor and support for both hybrid and classic recipients.

```toml
[dependencies]
age = { path = "../rage", default-features = false, features = ["armor", "legacy"] }
```

Diagnostics are English-only. They use ordinary Rust strings and require
no translation catalog, code generator or Cargo dependency patch.

## Checks

The minimum supported Rust version and pinned toolchain are Rust 1.89.0.

```sh
cargo test --locked --all-features
cargo test --locked --no-default-features --features armor,legacy
cargo audit --deny warnings
```

The test suite includes format vectors and the age testkit. Fuzz targets
live in `fuzz/` and use cargo-fuzz.

### Feature flags

- `armor` enables the `age::armor` module, which provides support for
  ASCII-armored age files.

- `async` enables asynchronous APIs for encryption and decryption.

- `cli-common` enables common helper functions for building age CLI tools.

- `legacy-decrypt` (enabled by default) enables decryption APIs for legacy identity
  kinds, specifically the non-post-quantum `age::{x25519, ssh}`.

- `legacy` (enabled by default) enables `legacy-decrypt` and additionally enables
  encryption APIs for legacy recipient kinds, specifically the non-post-quantum
  `age::{x25519, ssh, tag}`.

- `ssh` enables the `age::ssh` module, which allows for decrypting with existing SSH
  identity files. `age::ssh::Recipient` is deprecated for encryption.

- `web-sys` enables calculating the work factor for passphrase encryption with the
  [Performance timer](https://developer.mozilla.org/en-US/docs/Web/API/Performance)
  via the `web-sys` crate, when compiling for a WebAssembly target such as
  `wasm32-unknown-unknown`. This feature is ignored for the `wasm32-wasi` target,
  which supports [`std::time::SystemTime`](https://doc.rust-lang.org/stable/std/time/struct.SystemTime.html#underlying-system-calls).

- `unstable` enables in-development functionality. Anything behind this feature
  flag has no stability or interoperability guarantees.

## License

Licensed under either of

 * Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or
   http://www.apache.org/licenses/LICENSE-2.0)
 * MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
