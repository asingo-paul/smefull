# Bulk SMS App - Rust + Vanilla Web

A high-performance bulk SMS application built with Rust (Axum) backend and vanilla HTML/CSS/JS frontend.

## Features

- 🦀 **Rust Backend**: Fast, safe, and concurrent with Axum web framework
- 📱 **PWA Ready**: Installable on Android devices
- 📇 **Contact Management**: Manual entry, Contact Picker API, CSV import
- 💬 **Real-time Preview**: See exactly how your SMS will look
- 📊 **Smart SMS Counting**: GSM 7-bit and Unicode support
- 🎨 **Modern UI**: Clean blue/white design with geometric shapes
- ⚡ **High Performance**: Rust's zero-cost abstractions

## Tech Stack

- **Backend**: Rust + Axum + SQLx + Tokio
- **Frontend**: Vanilla HTML5 + CSS3 + JavaScript (ES6+)
- **Database**: SQLite (easily switchable to PostgreSQL)
- **SMS Provider**: Africa's Talking SDK ready

## Quick Start

### Prerequisites

- Rust 1.70+ (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)
- Modern web browser

### Installation

```bash
# Clone and setup
git clone <repo>
cd bulk-sms-app

# Install dependencies
cargo build

# Run the server
cargo run
```

Visit http://localhost:8000

### Configuration

Copy `.env.example` to `.env` and configure:

```bash
AT_USERNAME=sandbox
AT_API_KEY=your_africastalking_api_key
DATABASE_URL=sqlite:./bulk_sms.db
RUST_LOG=info
```

## SMS Providers (Kenya)

- **Africa's Talking**: ~KES 0.40-0.80/SMS (best Rust SDK)
- **Celcom Africa**: ~KES 0.25-0.40/SMS (cheapest)
- **Sender ID Registration**: ~KES 7,000 one-time

## What Can Be Built with Rust?

Rust is incredibly versatile for modern development:

### 🤖 AI & Machine Learning
- **Candle**: PyTorch-like ML framework in pure Rust
- **Linfa**: Scikit-learn equivalent for Rust
- **SmartCore**: Comprehensive ML library
- **Burn**: Deep learning framework
- **Example**: Build neural networks, computer vision, NLP models

### 🔧 Embedded & IoT
- **Arduino**: Use `avr-rust` for Arduino programming
- **Raspberry Pi**: Native Rust runs excellently on Pi
- **ESP32/ESP8266**: `esp-rs` ecosystem for WiFi microcontrollers
- **Real-time systems**: No garbage collector = predictable timing

### 🤖 Robotics
- **r2r**: ROS2 bindings for Rust
- **nalgebra**: Linear algebra for robotics calculations
- **tokio**: Async runtime perfect for sensor data processing
- **Example**: Autonomous drones, robotic arms, sensor networks

### 🌐 Web & Network
- **Axum/Warp**: High-performance web servers
- **Tokio**: Async networking stack
- **WebAssembly**: Rust compiles to WASM for browser apps
- **Example**: APIs, real-time chat, blockchain nodes

### 🎮 Game Development
- **Bevy**: Modern ECS game engine
- **macroquad**: Simple 2D games
- **wgpu**: Cross-platform graphics
- **Example**: Indie games, game servers, graphics engines

### 🔐 Systems & Security
- **Operating Systems**: Redox OS written in Rust
- **Cryptography**: RustCrypto ecosystem
- **Blockchain**: Solana, Polkadot built with Rust
- **Example**: Custom OS kernels, cryptocurrency, secure protocols

### 📊 Data & Analytics
- **Polars**: Lightning-fast DataFrame library
- **DataFusion**: Query engine for big data
- **Arrow**: Columnar data format
- **Example**: ETL pipelines, real-time analytics, data processing

## Why Rust for This Project?

1. **Performance**: 10-100x faster than Python for SMS processing
2. **Memory Safety**: No crashes from buffer overflows
3. **Concurrency**: Handle thousands of SMS requests simultaneously
4. **Reliability**: Catch bugs at compile time
5. **Deployment**: Single binary, no runtime dependencies

## Development

```bash
# Watch mode for development
cargo watch -x run

# Run tests
cargo test

# Build for production
cargo build --release

# Check code quality
cargo clippy
cargo fmt
```

## Deployment

### Docker
```dockerfile
FROM rust:1.70 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/bulk-sms-app /usr/local/bin/
COPY --from=builder /app/static /static
EXPOSE 8000
CMD ["bulk-sms-app"]
```

### Railway/Fly.io
- Single binary deployment
- No complex runtime setup
- Excellent performance per dollar

## License

MIT License - Build amazing things! 🚀