# 🚪 API Gateway in Rust

A high-performance, low-latency API Gateway built in Rust that bridges HTTP/JSON clients with gRPC backend services.

## 🎯 **Project Overview**

This API Gateway provides:
- **Protocol Translation**: HTTP/JSON → gRPC 
- **Authentication**: JWT-based per-tenant auth
- **Rate Limiting**: Redis-backed token bucket algorithm
- **Circuit Breaker**: Fault tolerance for upstream services
- **Observability**: OpenTelemetry tracing, structured logging, metrics
- **High Performance**: Built with Rust + Tokio for maximum throughput

## 🏗️ **Architecture**

```
┌─────────────┐    ┌─────────────────────┐    ┌─────────────────┐
│   Clients   │───▶│   API Gateway      │───▶│ Backend Services │
│             │    │                     │    │                 │
│ HTTP/JSON   │    │ • Authentication    │    │ gRPC Services   │
│             │    │ • Rate Limiting     │    │                 │
│             │    │ • Circuit Breaker   │    │                 │
│             │    │ • Observability     │    │                 │
└─────────────┘    └─────────────────────┘    └─────────────────┘
```

## 📦 **Project Structure**

This is a Rust workspace with multiple crates:

```
API-Gateway-Rust/
├── Cargo.toml          # Workspace configuration
├── proto/              # Protocol Buffer definitions & generated code
│   ├── proto/
│   │   └── echo.proto  # gRPC service definitions
│   ├── build.rs        # Code generation script
│   └── src/
│       └── lib.rs      # Generated Rust structs & traits
├── common/             # Shared utilities across services
│   └── src/
│       └── lib.rs      # Authentication, errors, tracing helpers
└── gateway/            # Main API Gateway application
    └── src/
        └── main.rs     # HTTP server & gRPC client logic
```

## 🛠️ **Prerequisites**

1. **Rust** (latest stable):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Protocol Buffer Compiler** (`protoc`):
   - **Windows**: Download from [Protocol Buffers releases](https://github.com/protocolbuffers/protobuf/releases)
   - **macOS**: `brew install protobuf`
   - **Ubuntu**: `sudo apt install protobuf-compiler`

3. **Redis** (for rate limiting):
   - **Windows**: [Redis on Windows](https://redis.io/docs/getting-started/installation/install-redis-on-windows/)
   - **macOS**: `brew install redis`
   - **Ubuntu**: `sudo apt install redis-server`

## 🚀 **Getting Started**

### **1. Clone the repository**
```bash
git clone https://github.com/YOUR_USERNAME/API-Gateway-Rust.git
cd API-Gateway-Rust
```

### **2. Build the project**
```bash
# Build all crates in the workspace
cargo build

# Or build individually
cargo build -p proto
cargo build -p common  
cargo build -p gateway
```

### **3. Run tests**
```bash
cargo test
```

### **4. Start the API Gateway**
```bash
cargo run -p gateway
```

## 🧪 **Development Workflow**

### **Adding new gRPC services:**
1. Update `proto/proto/*.proto` files
2. Run `cargo build -p proto` to regenerate Rust code
3. Implement the service trait in your backend
4. Add HTTP endpoints in the gateway

### **Code Generation:**
- Protocol Buffer definitions in `proto/proto/` automatically generate Rust code
- Generated code goes to `proto/src/generated/` (gitignored)
- Run `cargo build -p proto` to regenerate after proto changes

## 📋 **Roadmap**

### ✅ **Phase 1: Foundation** 
- [x] Workspace setup
- [x] Protocol Buffer definitions
- [x] Code generation pipeline
- [ ] Basic gRPC service implementation

### 🔄 **Phase 2: Core Features**
- [ ] HTTP server (JSON endpoints)
- [ ] gRPC client integration  
- [ ] Protocol translation layer
- [ ] Error handling & validation

### 📊 **Phase 3: Production Features**
- [ ] JWT authentication & authorization
- [ ] Redis-backed rate limiting
- [ ] Circuit breaker pattern
- [ ] OpenTelemetry integration
- [ ] Structured logging
- [ ] Health checks & metrics

### 🚀 **Phase 4: Optimization**
- [ ] Connection pooling
- [ ] Load balancing strategies
- [ ] Adaptive concurrency limiting
- [ ] Performance benchmarking

## 🤝 **Contributing**

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/amazing-feature`
3. Commit your changes: `git commit -m 'Add amazing feature'`
4. Push to the branch: `git push origin feature/amazing-feature`
5. Open a Pull Request

## 📄 **License**

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🏢 **Production Considerations**

This gateway is designed for production use with:
- **Target Performance**: 500+ RPS sustained
- **Latency Requirements**: <50ms p95 latency  
- **Reliability**: 99%+ success rate
- **Observability**: Full request tracing & metrics
- **Security**: Multi-tenant isolation & rate limiting
