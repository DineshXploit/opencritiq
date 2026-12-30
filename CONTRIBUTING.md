# Contributing to OpenCritiq

1. Fork the repository and create a feature branch.
2. Keep Web and Android adapters independent behind the `PlatformAdapter` trait.
3. Never introduce a database, cloud dependency, or shell-interpolated subprocess command.
4. Add unit/integration tests for new behavior (use `MockPlatformAdapter` for CI).
5. Run `cargo fmt --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`, and `npm run typecheck`.
6. Open a pull request describing what changed and what was verified.
