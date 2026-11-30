CRATE_DIR := $(abspath $(dir $(lastword $(MAKEFILE_LIST))))
REPO_ROOT := $(abspath $(CRATE_DIR)/../../..)
MATCHER_DIR := $(REPO_ROOT)/crates/utils/matcher

CARGO_ARGS := -p plugin-sanitizer --manifest-path $(REPO_ROOT)/Cargo.toml

include $(MATCHER_DIR)/Makefile
