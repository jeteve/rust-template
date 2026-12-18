# rust-template

A template to start rust projects.

## Cargo package structure.

The cargo layout is inspired by https://doc.rust-lang.org/cargo/guide/project-layout.html

# Features

## Github workflow

An example Rust workflow is in the `.github/` directory.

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
using the current best practice (criterion). See:
https://doc.rust-lang.org/cargo/commands/cargo-bench.html

To run the one simple benchmark from `benches`, run:

```sh
cargo bench
```

