# Development Setup

## Requirements

- rust stable
- cargo
- git
- platform specific build dependencies

## Clone

    git clone https://github.com/jagath-sajjan/russy.git
    cd russy

## Development Components

    rustup component add rustfmt clippy

## Compilation

    cargo check --workspace

## Testing

    cargo test --workspace

## Formatting

    cargo fmt --all

## Linting

    cargo clippy --workspace --all-targets -- -D warnings

## Running

    cargo run -p desktop

## Supported Platforms

Target platforms:

- Linux
- macOS
- Windows

Platform support remains experimental until
validated through continuous integration and
release testing.
