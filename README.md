# saxson.Rust <!-- omit in toc -->

SAX-like, streaming, event-driven JSON parser, for Rust

![Language](https://img.shields.io/badge/Rust-000000?style=flat&logo=rust&logoColor=white)
[![License](https://img.shields.io/badge/License-BSD_3--Clause-blue.svg)](https://opensource.org/licenses/BSD-3-Clause)
[![Crates.io](https://img.shields.io/crates/v/saxson.svg)](https://crates.io/crates/saxson)
[![GitHub release](https://img.shields.io/github/v/release/synesissoftware/saxson.Rust.svg)](https://github.com/synesissoftware/saxson.Rust/releases/latest)
![MSRV](https://img.shields.io/badge/MSRV-1.74-lightgrey)
[![CI](https://github.com/synesissoftware/saxson.Rust/actions/workflows/ci.yml/badge.svg)](https://github.com/synesissoftware/saxson.Rust/actions/workflows/ci.yml)
[![docs.rs](https://docs.rs/saxson/badge.svg)](https://docs.rs/saxson)


## Table of Contents <!-- omit in toc -->

- [Introduction](#introduction)
- [Developer Experience](#developer-experience)
- [Installation](#installation)
- [Components](#components)
  - [Constants](#constants)
  - [Enumerations](#enumerations)
  - [Features](#features)
  - [Functions](#functions)
  - [Macros](#macros)
  - [Structures](#structures)
  - [Traits](#traits)
- [Examples](#examples)
- [Project Information](#project-information)
  - [Where to get help](#where-to-get-help)
  - [Contribution guidelines](#contribution-guidelines)
  - [Minimum Supported Rust Version (MSRV)](#minimum-supported-rust-version-msrv)
  - [Dependencies](#dependencies)
    - [Efferent (fan-out)](#efferent-fan-out)
    - [Build Dependencies](#build-dependencies)
    - [Development Dependencies](#development-dependencies)
    - [Afferent (fan-in)](#afferent-fan-in)
  - [Related projects](#related-projects)
  - [License](#license)


## Introduction

**saxson** is a SAX-like JSON parser: it reads JSON as a stream and reports what it finds as a sequence of events, rather than building a document tree. It handles JSON only, and has no writer.

**saxson.Rust** is the **Rust** implementation. It is pure Rust, has no dependencies, and is not required by any of its sibling ports.

**saxson.Rust** is currently at **0.0.0**, a stake-out: it reserves the name and fixes the project structure, and ships the version identification (`version()`, `version_string()`, and the `VERSION*` constants) but no parsing API yet.


## Developer Experience

**saxson.Rust** builds with Cargo. The minimum supported Rust version is **1.74**.

```bash
cargo test
cargo run --example versions
```

**The simplest use case** is to report the version:

```rust
fn main() {
    println!("saxson: v{} ({:#010x})", saxson::version_string(), saxson::version());
}
```

This is exactly what `examples/versions/main.rs` does; it prints `saxson: v0.0.0 (0x00000000)`.


## Installation

Reference in **Cargo.toml** in the usual way:

```toml
saxson = { version = "0.0" }
```


## Components

### Constants

* `VERSION_MAJOR`, `VERSION_MINOR`, `VERSION_PATCH` — the components of the version;
* `VERSION_RELSTATUS` — the release-status byte (`0x00` is pre-alpha), as in `SAXSON_VER` of **saxson** for C;
* `VERSION` — the version as a string;


### Enumerations

None defined at this time.


### Features

The following crate features are defined:

* `null-feature` — a feature that has no effect (useful for simplifying driver scripts);


### Functions

* `version()` — the packed version, in the `SAXSON_VER` layout (major, minor, patch, and release status, one byte each);
* `version_string()` — the version as a string;


### Macros

None defined at this time.


### Structures

None defined at this time.


### Traits

None defined at this time.


## Examples

Examples can be found in `examples/`:

* `examples/versions/main.rs` — shows version identification;


## Project Information

### Where to get help

[GitHub Page](https://github.com/synesissoftware/saxson.Rust "GitHub Page")


### Contribution guidelines

Defect reports, feature requests, and pull requests are welcome on https://github.com/synesissoftware/saxson.Rust.


### Minimum Supported Rust Version (MSRV)

The declared Minimum Supported Rust Version (MSRV) for **saxson.Rust** is **1.74**.

This MSRV guarantee applies to the library crate itself, its runtime dependencies (`[dependencies]`), and its build dependencies (`[build-dependencies]`). Downstream consumers compiling this crate as a dependency are guaranteed that it builds cleanly on the declared MSRV toolchain.

Development dependencies (`[dev-dependencies]`, such as benchmarking frameworks like **criterion**) may require newer Rust toolchains for local development or performance testing. These dev-dependencies are never fetched or compiled by downstream consumers and do not affect the library's MSRV guarantee.


### Dependencies

#### Efferent (fan-out)

Libraries upon which **saxson.Rust** depends:

* None currently.


#### Build Dependencies

None currently.


#### Development Dependencies

None currently.


#### Afferent (fan-in)

None currently.


### Related projects

**saxson** is a family of ports of the same idea to different languages. Each is in its own repository.

| Project | Language |
| ------- | -------- |
| [**saxson**](https://github.com/synesissoftware/saxson) | C |
| [**saxson.Go**](https://github.com/synesissoftware/saxson.Go) | Go |
| [**saxson.NET**](https://github.com/synesissoftware/saxson.NET) | .NET |
| [**saxson.Python**](https://github.com/synesissoftware/saxson.Python) | Python |
| [**saxson.Ruby**](https://github.com/synesissoftware/saxson.Ruby) | Ruby |
| [**saxson.Zig**](https://github.com/synesissoftware/saxson.Zig) | Zig |


### License

**saxson.Rust** is released under the 3-clause BSD license. See [LICENSE](./LICENSE) for details.

<!-- ########################### end of file ########################### -->
