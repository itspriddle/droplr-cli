.PHONY: all build release check test lint fmt fmt-check clean

all: fmt-check lint test build

build:
	cargo build

release:
	cargo build --release

check:
	cargo check

test:
	cargo test

lint:
	cargo clippy -- -D warnings

fmt:
	cargo fmt

fmt-check:
	cargo fmt --check

clean:
	cargo clean
