.PHONY: build build-wasm test fmt clippy clean

build: build-wasm

build-wasm:
	cargo build --target wasm32v1-none --release

test:
	cargo test

fmt:
	cargo fmt --all

clippy:
	cargo clippy --all-targets -- -D warnings

clean:
	cargo clean
