.PHONY: all check fmt clippy test bench audit deny build doc clean

# Run all CI checks locally
check: fmt clippy test

# Everything, with the supply chain; needs the network for the advisories
all: check audit deny doc

# Format check
fmt:
	cargo fmt --all -- --check

# Lint (zero warnings)
clippy:
	cargo clippy --all-targets -- -D warnings

# Run test suite
test:
	cargo test

# Run benchmarks (criterion)
bench:
	cargo bench

# Security audit
audit:
	cargo audit

# Supply-chain checks (license + advisory + source)
deny:
	cargo deny check

# Build release
build:
	cargo build --release
	@echo "Binary: target/release/abacus"

# Generate documentation
doc:
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

# Clean build artifacts
clean:
	cargo clean
