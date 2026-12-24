CARGO_TARGET_DIR := $(CURDIR)/artifacts/target
export CARGO_TARGET_DIR

.PHONY: check fmt lint test
check: fmt lint test
fmt:
	cargo fmt --all -- --check
lint:
	cargo clippy --locked --workspace --all-targets -- -D warnings
test:
	cargo test --locked --workspace
