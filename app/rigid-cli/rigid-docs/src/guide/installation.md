# Installation

There is currently one way to install the `rig` CLI: build it from source with Rust.

## Build from source using Rust

To build the `rig` executable from source, you will first need to install Rust and Cargo. Follow the instructions on the [Rust installation page]. `rig` currently requires at least Rust version 1.88 (required by `askama`).

Once you have installed Rust, run the following from the repository root to build and install `rig`:

```bash
cd app/rigid-cli
cargo install --path .
```

This will put the `rig` binary in Cargo's bin directory, `~/.cargo/bin`.

### Building without installing

To build the binary without installing it, run this inside `app/rigid-cli`:

```bash
cargo build --release
```

The binary is written to `target/release/rig`.

## Checking the installation

Check that it works:

```bash
rig --version
rig --help
```

## Modifying and contributing

If you are interested in making modifications to `rig` itself, read [For developers](../for_developers/index.html).

[Rust installation page]: https://www.rust-lang.org/tools/install
