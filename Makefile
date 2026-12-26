# The minimum supported Rust version, as a rustup toolchain name.
MSRV = $(shell sed -n 's/^rust-version = "\([0-9]*\.[0-9]*\)"$$/\1.0/p' Cargo.toml)

.PHONY: build release test lint fmt check msrv conformance clean install release-patch release-minor release-major update-deps

build:
	cargo build

release:
	cargo build --release

test:
	cargo nextest run

lint:
	cargo fmt -- --check
	cargo clippy --all-targets -- -D warnings

fmt:
	cargo fmt

check: lint test

# Check that the crate builds on the declared minimum supported Rust version.
msrv:
	cargo +$(MSRV) check --locked --all-targets

# Score the binary against The CLI Spec (clispec.dev). Requires `clispec`.
conformance: release
	clispec score ./target/release/yoto-cli

clean:
	cargo clean

install: release
	mkdir -p ~/.local/bin
	cp target/release/yoto-cli ~/.local/bin/yoto-cli

update-deps:
	upd --apply --max-bump minor --lang rust,actions

release-patch:
	vership bump patch

release-minor:
	vership bump minor

release-major:
	vership bump major

.PHONY: prepare-dependency-ci
prepare-dependency-ci:
	cargo install --locked --version 0.9.152 cargo-nextest
