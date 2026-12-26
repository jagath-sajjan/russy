# Contributing to Russy

Thank you for your interest in contributing to Russy.

## Ways to Contribute

- Rust development.
- Bug reports.
- Documentation improvements.
- Testing.
- User interface design.
- Accessibility improvements.
- Performance optimization.
- Protocol interoperability.

## Development Setup

    git clone https://github.com/jagath-sajjan/russy.git
    cd russy

    rustup component add rustfmt clippy

    cargo check --workspace
    cargo test --workspace

## Development Guidelines

- Follow standard Rust conventions.
- Prefer simple and maintainable implementations.
- Avoid unnecessary dependencies.
- Document public interfaces.
- Include tests for new functionality.
- Preserve Matrix interoperability.
- Never commit credentials or access tokens.
- Avoid custom cryptographic implementations.

## Verification

Before submitting a pull request, run:

    cargo fmt --all --check
    cargo check --workspace --locked
    cargo test --workspace --locked
    cargo clippy --workspace --all-targets --locked -- -D warnings

## Commit Messages

Use descriptive conventional commit messages.

Examples:

    feat: implement homeserver discovery
    fix: handle connection failures
    docs: update architecture documentation
    test: add connectivity tests
    refactor: simplify application state
    chore: update development dependencies

## Pull Requests

- Explain the purpose of the changes.
- Keep changes focused.
- Include relevant tests.
- Update documentation when necessary.
- Ensure continuous integration checks pass.

## Security

Report security vulnerabilities according to SECURITY.md.

## License

By contributing to Russy, you agree that your
contributions are licensed under the project's license.

Run cargo fmt --all and cargo check --workspace before the locked checks.
Use loopback mocks for CI. Keep public network checks ignored by default.
Describe which platforms were launched and which were only compiled.
For account-dependent tests use the [manual checklist](docs/development/setup.md).
Do not post recovery material or chat transcripts in test reports.
