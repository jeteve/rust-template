#! /usr/bin/sh

set -xe

cargo install cargo-binstall
cargo binstall cargo-tarpaulin --no-confirm