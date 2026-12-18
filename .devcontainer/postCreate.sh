#! /usr/bin/sh

set -xe

cargo install --locked cargo-audit

# cargo install cargo-binstall
# cargo binstall cargo-tarpaulin --no-confirm

cargo install --locked cargo-tarpaulin
