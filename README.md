# Configuration
### copy config.example.json into config.json and modify it to your needs.

# test

A Rust library project with CI/CD pipeline for automated testing, formatting, and linting.

## Features

This project includes:
- Basic mathematical operations (add, subtract, multiply)
- Comprehensive unit tests
- CI/CD pipeline with GitHub Actions

## CI/CD Pipeline

The project includes automated GitHub Actions workflows that run on every push and pull request:

- **Format Check**: Ensures code is formatted according to Rust standards using `cargo fmt`
- **Clippy Lint**: Runs Clippy linter to catch common mistakes and improve code quality
- **Test**: Runs all unit tests and doc tests
- **Build**: Builds the project in release mode

## Local Development

### Prerequisites
- Rust (stable toolchain)

### Build the project
```bash
cargo build
```

### Run tests
```bash
cargo test
```

### Check formatting
```bash
cargo fmt --all -- --check
```

### Run Clippy
```bash
cargo clippy --all-targets --all-features -- -D warnings
```

### Build release
```bash
cargo build --release
```

## License

This project is provided as-is for demonstration purposes.