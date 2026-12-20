# rust-template

A template to start rust projects.

## Cargo package structure.

The cargo layout is inspired by https://doc.rust-lang.org/cargo/guide/project-layout.html

# Features

## Github workflow

An example Rust workflow is in the `.github/` directory.

## Property testing

This implements a [property testing example](https://rustprojectprimer.com/testing/property.html) in `test/property_tests.rs`.

Property testing is run as part of the standard `cargo test`.

## Dependency security audit

This installs `cargo audit` that allows scanning the dependencies for security issues. This is included in the github audit workflow.

Run

```sh
cargo audit --deny warnings
```

If there are any errors, run `cargo update` to upgrade dependencies in the the whole `Cargo.lock` file in one go.

## Code coverage

This uses [Tarpaulin](https://github.com/xd009642/tarpaulin) to measure unit test code coverage. This is included in the github rust workflow

If you use the [devcontainer](https://containers.dev/), it's already installed.

Run tarpaulin like this:

```sh
cargo tarpaulin --all-features \
    --exclude-files "benches/*" \
    --exclude-files "src/bin/*"  \
    --run-types Tests --run-types Doctests --run-types Lib \
    --timeout 120
```


## Benchmarking

At time of writing, native benchmarking is not considered stable, so this contains an example of
using the current popular benchmark framework [criterion](https://crates.io/crates/criterion).

To run the one simple benchmark from `benches`, run:

```sh
cargo bench
```

