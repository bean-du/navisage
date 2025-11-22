# Contributing to Navisage

Thank you for your interest in contributing to Navisage! We welcome contributions of all kinds.

## 📋 Table of Contents

- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Running Tests](#running-tests)
- [Code Style](#code-style)
- [Submitting Changes](#submitting-changes)

## 🚀 Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/navisage.git`
3. Create a feature branch: `git checkout -b my-feature`
4. Make your changes
5. Run tests: `cargo test`
6. Commit: `git commit -am 'Add feature'`
7. Push: `git push origin my-feature`
8. Create a Pull Request

## 🛠️ Development Setup

### Prerequisites

- Rust 1.70+ ([Install](https://rustup.rs/))
- Git

### Build

```bash
# Clone the repository
git clone https://github.com/YOUR_USERNAME/navisage.git
cd navisage

# Build
cargo build

# Build with all language features
cargo build --features all-languages
```

## 🧪 Running Tests

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_navisage_client_basic_workflow

# Run examples
cargo run --example production_demo
cargo run --example multi_language_demo
```

## 📝 Code Style

- Follow [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Use `rustfmt`: `cargo fmt`
- Use `clippy`: `cargo clippy`
- Add documentation comments for public APIs
- Write tests for new features

### Documentation

All public APIs should have:
```rust
/// Brief description
///
/// Detailed explanation if needed.
///
/// # Examples
///
/// ```
/// # use navisage::NavisageClient;
/// // Example code
/// ```
///
/// # Errors
///
/// Returns error if...
pub fn my_function() -> Result<()> {
    // implementation
}
```

## 🔄 Submitting Changes

### Pull Request Process

1. **Update Documentation**: Update README.md if needed
2. **Add Tests**: Include tests for new features
3. **Run CI Checks**: Ensure `cargo test` and `cargo clippy` pass
4. **Write Clear Commits**: Use descriptive commit messages
5. **Update Changelog**: Add entry to CHANGELOG.md

### Commit Message Format

```
type: subject

body

footer
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Formatting
- `refactor`: Code restructuring
- `test`: Adding tests
- `chore`: Maintenance

Example:
```
feat: add support for Ruby language

- Added tree-sitter-ruby dependency
- Updated LanguageRegistry
- Added tests

Closes #123
```

## 🐛 Reporting Bugs

Use [GitHub Issues](https://github.com/YOUR_USERNAME/navisage/issues) and include:

- Rust version (`rustc --version`)
- Navisage version
- Steps to reproduce
- Expected vs actual behavior
- Code sample if applicable

## 💡 Feature Requests

We welcome feature requests! Please:

- Check existing issues first
- Describe the use case
- Explain why it's valuable
- Consider backward compatibility

## 📜 Code of Conduct

Be respectful and constructive. We follow the [Rust Code of Conduct](https://www.rust-lang.org/policies/code-of-conduct).

## ❓ Questions

- GitHub Discussions for questions
- GitHub Issues for bugs/features

Thank you for contributing! 🙏
