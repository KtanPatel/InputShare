# Contributing to InputShare

Thank you for your interest in contributing to InputShare!

## How to Contribute

### Reporting Bugs
- Check if the bug is already reported in [Issues](https://github.com/KtanPatel/InputShare/issues)
- Create a new issue with detailed description, steps to reproduce, and system info

### Suggesting Features
- Open an issue with the `enhancement` label
- Describe the feature and its use case

### Pull Requests
1. Fork the repository
2. Create a feature branch: `git checkout -b feature-name`
3. Make your changes
4. Test on all platforms (Windows, Linux, macOS)
5. Commit: `git commit -m "Add feature"`
6. Push: `git push origin feature-name`
7. Open a Pull Request

## Development Setup

### Prerequisites
- Rust 1.70+
- Git

### Build
```bash
cargo build
```

### Test
```bash
cargo test
```

### Run
```bash
cargo run -- server
cargo run -- client --host 127.0.0.1
```

## Code Style
- Follow Rust standard formatting: `cargo fmt`
- Run clippy: `cargo clippy`
- Keep code minimal and efficient

## Areas for Contribution
- [ ] Add encryption (TLS)
- [ ] Add authentication
- [ ] GUI interface
- [ ] Auto-discovery (mDNS)
- [ ] Additional device support
- [ ] Performance optimizations
- [ ] Documentation improvements
- [ ] Platform-specific bug fixes

## License
By contributing, you agree that your contributions will be licensed under the MIT License.
