# Contributing to Clipora

Clipora, developed by Digital Tres, is a local-first Windows project. Linux and macOS backends are planned, not supported. Read [README.md](README.md) for prerequisites. Please use fictional test data and never submit private captures, credentials or personal information.

After `npm ci`, run:

```powershell
npm test
npm run typecheck
npm run build
cargo test --locked --manifest-path crates/clipora-core/Cargo.toml
cargo test --locked --manifest-path crates/clipora-platform/Cargo.toml
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

Describe changes, tests and untested Windows configurations in the pull request. ShareX is a behavioral reference only: do not copy its code or assets. Review licenses before adding dependencies. By contributing, you agree your contributions are licensed under the project's MIT license. Follow the [Code of Conduct](CODE_OF_CONDUCT.md).
