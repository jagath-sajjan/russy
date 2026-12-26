# Russy

A free and open source decentralized community communication client.

## Overview

Russy aims to provide a modern alternative to centralized
community communication platforms while preserving user
privacy, interoperability, and freedom of infrastructure.

## Project Goals

- Decentralized communication.
- Native desktop performance.
- Low resource consumption.
- End-to-end encrypted messaging.
- Community and channel management.
- Voice and video communication.
- Cross platform compatibility.
- No advertisements or mandatory telemetry.
- Compatibility with the Matrix ecosystem.

## Development Status

Russy is currently in early development.

The project is not yet suitable for production use.
The goals listed above represent planned functionality,
not currently implemented features.

## Technology

- Rust
- Matrix Protocol
- Matrix Rust SDK
- Tokio
- Cargo Workspaces

## Repository Structure

| Directory | Purpose |
| --- | --- |
| `apps/desktop` | Desktop application |
| `crates/client-core` | Application logic |
| `crates/matrix-service` | Matrix integration |
| `docs` | Project documentation |
| `.github` | Repository automation |

## Building from Source

Requirements:

- Rust stable
- Cargo
- Git

Clone the repository:

    git clone https://github.com/jagath-sajjan/russy.git
    cd russy

Build:

    cargo build --workspace

Test:

    cargo test --workspace

Run:

    cargo run -p desktop

## Documentation

- [Architecture](docs/architecture/overview.md)
- [Architecture Decisions](docs/architecture/decisions.md)
- [Development Setup](docs/development/setup.md)
- [Development Log](docs/development/development-log.md)
- [Roadmap](ROADMAP.md)
- [Contributing](CONTRIBUTING.md)
- [Security Policy](SECURITY.md)

## Contributing

Contributions, bug reports, documentation improvements,
and technical discussions are welcome.

## License

Russy is licensed under the GNU General Public License v3.0.

See [LICENSE](LICENSE) for details.

## Disclaimer

Russy is an independent project and is not affiliated.
