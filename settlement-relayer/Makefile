.PHONY: build test clean deploy

# Build Anchor program
build:
	cd programs/settlement-relayer && anchor build

# Run Anchor tests
test-anchor:
	cd programs/settlement-relayer && anchor test

# Run Rust backend tests
test-rust:
	cd relayer-service && cargo test

# Run all tests
test: test-anchor test-rust

# Clean build artifacts
clean:
	cd programs/settlement-relayer && anchor clean
	cd relayer-service && cargo clean

# Deploy to localnet
deploy-localnet:
	cd programs/settlement-relayer && anchor deploy

# Run database migrations
migrate:
	cd relayer-service && sqlx migrate run

# Start relayer service
run:
	cd relayer-service && cargo run

# Format code
fmt:
	cd programs/settlement-relayer && cargo fmt
	cd relayer-service && cargo fmt

# Lint code
lint:
	cd programs/settlement-relayer && cargo clippy
	cd relayer-service && cargo clippy

