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

The default features include localization. Enable `i18n` explicitly when
using a custom feature set to access `age::localizer()`. This workspace
pins an upstream i18n-config revision to replace basic-toml. Cargo applies
patches only at the workspace root. English-only consumers need no patch.

## Checks

```sh
cargo test --locked --workspace --all-features
cargo test --locked -p age --no-default-features --features armor,legacy
cargo audit --deny warnings
```

The test suite includes format vectors and the age testkit. Fuzz targets
remain in `fuzz/` and `fuzz-afl/`. See [contributing](docs/CONTRIBUTING.md)
for localization maintenance.

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
