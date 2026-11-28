# Contributing to DenseKick

Thank you for contributing! This project follows standard Rust practices.

## Development Setup

```bash
git clone https://github.com/tatopenn-cell/Dense-Kick.git
cd Dense-Kick
cargo build --features vst3,clap,standalone
```

## Code Style

- Run `cargo fmt` before committing
- Run `cargo clippy --all-targets --all-features -- -D warnings` — must pass
- Follow Rust API Guidelines

## Testing

```bash
cargo test --all-features
```

## Pull Request Process

1. Fork the repo
2. Create feature branch (`git checkout -b feature/amazing-feature`)
3. Make changes with tests
4. Ensure `cargo fmt`, `cargo clippy`, `cargo test` pass
5. Commit with conventional commits: `feat:`, `fix:`, `chore:`, `docs:`, `refactor:`
6. Push and open PR

## Reporting Issues

Use the issue templates for:
- Bug reports
- Feature requests
- Preset suggestions

## License

By contributing, you agree your contributions will be licensed under MIT.