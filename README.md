# rust-template

An intentionally over-engineered template to start Rust projects or improve an existing Rust project.

## Principles

Only uses pure Rust ecosystem open source tools. No freemium third party services.

## Environment

This is best used with devcontainers.

## Cargo package structure.

The cargo layout is inspired by https://doc.rust-lang.org/cargo/guide/project-layout.html

# Features

## Github workflow

An example Rust workflow is in the `.github/` directory.

## Code quality aspects

### Linting

This uses clippy. The CI has a zero warning policy.

### Property testing

This implements a [property testing example](https://rustprojectprimer.com/testing/property.html) in `test/property_tests.rs`.

Property testing is run as part of the standard `cargo test`.


### Benchmarking

At time of writing, native benchmarking is not considered stable, so this contains an example of
using the current popular benchmark framework [criterion](https://crates.io/crates/criterion).

To run the one simple benchmark from `benches`, run:

```sh
cargo bench
```

### Dependency security audit

This installs `cargo audit` that allows scanning the dependencies for security issues. This is included in the github audit workflow.

Run

```sh
cargo audit --deny warnings
```

If there are any errors, run `cargo update` to upgrade dependencies in the the whole `Cargo.lock` file in one go.

## Test suite quality aspects

### Code coverage

This uses [Tarpaulin](https://github.com/xd009642/tarpaulin) to measure unit test code coverage. This is included in the github rust workflow.

Run `.devcontainer/install-tarpaulin.sh` to install it locally.


Run tarpaulin like this:

```sh
cargo tarpaulin --all-features \
    --exclude-files "benches/*" \
    --exclude-files "src/bin/*"  \
    --run-types Tests --run-types Doctests --run-types Lib \
    --timeout 120
```

### Mutation testing

This uses [cargo mutants](https://mutants.rs/) to implement mutation testing, going beyond
code coverage metrics to assess the completeness of the test suite.

This is also implemented in the CI workflow. Note that in the workflow, mutation testing
uses the test coverage report to mutate only files covered by unit tests.


