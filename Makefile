# Checks of this mod. The native build of the client is craftorio-launcher's scripts/horizon-native-client.sh;
# the server engine's build is craftorio/horizon-server's.
# The Rust of Horizon's launcher, the one that builds the native mod.
export RUSTUP_TOOLCHAIN ?= 1.99.1
export PATH := $(HOME)/.cargo/bin:$(PATH)

.PHONY: hooks check
hooks:
	git config core.hooksPath .githooks

check:
	scripts/max-lines.sh
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test
	# the core as a WebAssembly mod builds it in: no native mod, no demo
	cargo clippy --lib --target wasm32-unknown-unknown -- -D warnings
