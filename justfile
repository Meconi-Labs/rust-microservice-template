set shell := ["bash", "-euo", "pipefail", "-c"]

# Run all unit and integration tests across the workspace
test:
    cargo test --workspace

# Extract `crates/core` to Lean 4 using Hax
extract:
    cd crates/core && cargo hax into lean

# Verify `crates/core` Lean 4 proofs
verify:
    cd crates/core/proofs/lean && lake build

# Run the Axum HTTP microservice (port 8080)
run-http:
    cargo run -p http-service

# Run the Tonic gRPC microservice (port 50051)
run-grpc:
    cargo run -p grpc-service

# Format, clippy, and test
check:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
