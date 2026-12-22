# amphi-sdk

Public Rust SDK and C ABI definitions for native Amphi extensions.

The SDK is intentionally independent of the Amphi engine. Extension authors can
compile against this crate and `include/amphi.h` without depending on the core
source tree. The engine supplies the ABI host table at load time.

## Scope

- ABI v1 data structures and version constants;
- safe helpers and macros for native extension entry points;
- provider, command, hook, type and language descriptors;
- `LanguageHostService` v1 operation constants and JSON request helper;
- matching `AMPHI_LANGUAGE_*` macros in `include/amphi.h` for C extensions;
- the public C header in `include/amphi.h`.

The SDK does not contain the engine, catalog implementation, executor, or any
private Amphi crate.

The ABI v1 compatibility policy and release gates are documented in
[`docs/abi-v1.md`](docs/abi-v1.md). The SDK is still `0.x`; ABI v1 is the
current incubating contract and is not yet a `1.0` compatibility promise.

## License

The SDK is licensed under the Apache License, Version 2.0. See `LICENSE`.
