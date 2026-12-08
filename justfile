# List recipes
default:
    @just --list

# Run the test suite
test:
    cargo test

# Build an optimized binary
build:
    cargo build --release

# Test, then install the binary into ~/.cargo/bin (on PATH)
deploy: test
    cargo install --path . --locked
