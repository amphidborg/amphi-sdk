# Amphi native ABI v1

This document is the compatibility policy for the public native extension ABI.

## Status

ABI v1 is the current incubating contract. The SDK remains `0.x`; this document
does not promise that the overall SDK is already a `1.0` release.

The engine accepts a package only when its manifest requests an ABI version it
knows. A package must export `amphi_abi_version()` and return
`AMPHI_ABI_V1`/`ABI_V1`.

## Rules for v1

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
- v1 changes are additive only: new tail fields may be introduced behind the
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

The SDK is not promoted to `1.0` until these checks have run against a release
candidate and the deprecation policy is approved.
