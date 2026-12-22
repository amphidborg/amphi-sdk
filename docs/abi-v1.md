# Amphi native ABI 1.0

This document is the compatibility policy for the public native extension ABI.

## Status

ABI 1.0 is the fixed binary contract for the alpha and beta periods. The SDK
crate may remain `0.x`; its package version is independent from the ABI version
and does not weaken the ABI compatibility promise.

The engine accepts a package only when its manifest requests an ABI version it
knows. A package must export `amphi_abi_version()` and return
`AMPHI_ABI_V1`/`ABI_V1`.

## Rules for ABI 1.0

- The boundary is C ABI with `#[repr(C)]` Rust definitions mirrored by
  `include/amphi.h`.
- Every extensible definition starts with a `size` field. The engine reads only
  the fields covered by that size and rejects unsupported required fields.
- Function pointers are optional only where the header documents them as
  optional. A null required callback is an invalid registration.
- The host table has `abi_version` and `size`; extensions must not read fields
  beyond the advertised size.
- OIDs, native IDs and catalog ownership are assigned by the engine. An
  extension may observe engine-assigned identities but cannot choose them.
- A native panic or exception must not cross the C boundary. SDK helpers convert
  panics into an error return where the callback contract permits it.
- ABI 1.0 changes are additive only: new tail fields may be introduced behind the
  `size` prefix, and new services use a separate versioned service name/version.
  Existing fields, callback signatures and meanings are frozen.
- Removing a field, changing a field's meaning, changing a callback signature,
  or changing the meaning of an existing service requires ABI v2.

## Compatibility test requirements

Every SDK change must keep all of the following green:

1. the Rust layout/invariant tests in `amphi-sdk`;
2. compilation of `include/amphi.h` as C11;
3. the engine's native loader tests against a real package;
4. at least one public extension compiled without the core source tree.

The ABI remains `1.0` throughout alpha and beta. A breaking change requires
ABI 2.0 and an explicit migration decision. The SDK crate's own `1.0` release
and crates.io publication remain separate distribution decisions.
