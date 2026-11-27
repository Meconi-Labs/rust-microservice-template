# rust-microservice-template

A Cargo workspace template for Rust microservices with both **HTTP (Axum + JSON/Protobuf)** and **gRPC (Tonic + Protobuf)** services, backed by a formally verified pure core package ([`rust-hax-lean-template`](https://github.com/Meconi-Labs/rust-hax-lean-template)).

## Workspace Layout

```text
.
├── Cargo.toml                     # Workspace root + shared dependencies
├── justfile                       # `test`, `extract`, `verify`, `run-http`, `run-grpc`, `check`
├── proto/
│   └── service.proto              # Shared Protobuf messages & gRPC service contract
└── crates/
    ├── core/                      # Pure microservice domain logic + Hax/Lean 4 proofs
    ├── proto/                     # Generated prost/tonic types (`service_proto`)
    ├── http-service/              # Axum REST/Protobuf microservice (port 8080)
    └── grpc-service/              # Tonic gRPC microservice (port 50051)
```

> **Where to put code you want verified with Lean 4:** Put pure domain logic and `#[hax_lib::...]` contracts in `crates/core/src/lib.rs`, and theorems in `crates/core/proofs/lean/Proofs.lean`. Keep all I/O (HTTP, gRPC, DB) in `http-service` / `grpc-service`.

## Prerequisites

- Rust (`cargo` / `rustc`)
- `protoc` (`brew install protobuf` on macOS, or `protobuf-compiler` on Debian/Ubuntu)

## Quick Start

```bash
# Run all workspace tests
cargo test --workspace

# Start the Axum HTTP service (JSON + application/x-protobuf)
cargo run -p http-service

# Start the Tonic gRPC service
cargo run -p grpc-service
```

### Example HTTP Requests

```bash
# Health check
curl http://localhost:8080/health

# JSON clamp
curl -X POST http://localhost:8080/v1/clamp \
  -H 'Content-Type: application/json' \
  -d '{"value": 42, "min": 1, "max": 10}'
```

## Docker

Each service has its own multi-stage `Dockerfile` built from the workspace root:

```bash
docker build -f crates/http-service/Dockerfile -t http-service .
docker build -f crates/grpc-service/Dockerfile -t grpc-service .
```
