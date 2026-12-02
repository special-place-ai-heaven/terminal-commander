<p align="center">
  <img
    src="./docs/terminal-commander-dark.png#gh-dark-mode-only"
    alt="Terminal Commander — Full signal. No noise."
    width="100%">
  <img
    src="./docs/terminal-commander-light.png#gh-light-mode-only"
    alt="Terminal Commander — Full signal. No noise."
    width="100%">
</p>

# Terminal Commander

Terminal Commander is a local MCP server for coding agents. It supervises builds, tests, and other long-running or noisy work, returning matching output and a verifiable job outcome in place of a full terminal transcript.

[![npm version](https://img.shields.io/npm/v/terminal-commander)](https://www.npmjs.com/package/terminal-commander)
[![Build status](https://github.com/special-place-ai-heaven/terminal-commander/actions/workflows/npm-binary-build.yml/badge.svg?branch=main)](https://github.com/special-place-ai-heaven/terminal-commander/actions/workflows/npm-binary-build.yml)

[Quick start](#quick-start) · [User guide](https://github.com/special-place-ai-heaven/terminal-commander/wiki/User-Guide) · [Dependency inventory](https://github.com/special-place-ai-heaven/terminal-commander/wiki/Dependency-Inventory) · [Releases](https://github.com/special-place-ai-heaven/terminal-commander/releases)

## Quick start

Install with Node.js 18+ and npm 8+ on Windows x64, Linux x64, or Linux arm64. For WSL agents, install inside the distro.

```sh
npm install -g terminal-commander@latest
```

Restart your coding agent after installation. Code Mode is the default. If your client needs manual setup, follow the [harness configuration guide](https://github.com/special-place-ai-heaven/terminal-commander/wiki/User-Guide#harness-configuration).

## What you can do

- Supervise builds, tests, and background jobs with cancellation and a recorded exit status.
- Turn noisy logs into structured signals and read a bounded window around an error.
- Reuse rules and command recipes, watch files, and run interactive terminal sessions.
- Combine job startup, waiting, and status in one Code Mode call, or embed the same runtime in a Rust host.

Use a native tool for quick, bounded local work. Use TC when a command needs supervision, output filtering, or a job handle.

## Documentation

- [User guide](https://github.com/special-place-ai-heaven/terminal-commander/wiki/User-Guide) covers harness setup, tool surfaces, benchmarks, architecture, embedding, platform support, and policy.
- [Dependency inventory](https://github.com/special-place-ai-heaven/terminal-commander/wiki/Dependency-Inventory) lists every locked Rust dependency by criticality, the features it enables, and where it is used.
- [Contributing](CONTRIBUTING.md) covers working on the source.

## License

[PolyForm Noncommercial License 1.0.0](LICENSE). Commercial use requires a separate license. See [NOTICE](NOTICE) for attribution.
