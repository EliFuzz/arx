.PHONY: lint
lint:
	cargo clean
	cargo build --workspace --all-features
	cargo fmt --all
	cargo clippy --fix --workspace --all-features --all-targets --allow-dirty --allow-staged -- -D warnings
