MAKEFILE_DIR := $(abspath $(dir $(lastword $(MAKEFILE_LIST))))

MATCHER_DIR := $(MAKEFILE_DIR)/crates/utils/matcher
CARGO_WORKSPACE_ARGS ?= --workspace --all-features

UNAME := $(shell uname)
ifeq ($(UNAME), Darwin)
BINDGEN_EXTRA_CLANG_ARGS = -isysroot $(shell xcrun --show-sdk-path)
endif

.PHONY: build
build: vectorscan
	BINDGEN_EXTRA_CLANG_ARGS="$(BINDGEN_EXTRA_CLANG_ARGS)" cargo build $(CARGO_WORKSPACE_ARGS)

.PHONY: lint
lint: vectorscan
	cargo fmt --all
	BINDGEN_EXTRA_CLANG_ARGS="$(BINDGEN_EXTRA_CLANG_ARGS)" cargo clippy --fix $(CARGO_WORKSPACE_ARGS) --all-targets --allow-dirty --allow-staged -- -D warnings

.PHONY: test
test: vectorscan
	BINDGEN_EXTRA_CLANG_ARGS="$(BINDGEN_EXTRA_CLANG_ARGS)" cargo test $(CARGO_WORKSPACE_ARGS) --all-targets

.PHONY: clean
clean:
	@$(MAKE) -C $(MATCHER_DIR) clean
	cargo clean

.PHONY: vectorscan
vectorscan:
	@$(MAKE) -C $(MATCHER_DIR) vectorscan
