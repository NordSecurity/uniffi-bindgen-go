### v0.8.0+v0.32.2
- **BREAKING** Upgrade to `uniffi-rs` v0.32.2
- **BREAKING** Bump MSRV to 1.90
- **BREAKING** `--config` now takes a UniFFI global config file (`[defaults]`, `[crates.<name>]`,
  `[crate-roots]`). Files with any other top-level section, such as an old-style `[bindings.go]`,
  are rejected with an error, see docs/CONFIGURATION.md
- **BREAKING** Byte arguments taken by reference must be spelled `&[u8]`. Other spellings, such as
  `&Vec<u8>`, compile but crash at runtime: UniFFI v0.32 picks the Rust-side FFI type from the
  literal syntax, and its metadata doesn't say which one it picked
- **BREAKING** Async functions can't take bytes by reference: UniFFI v0.32 doesn't support `&[u8]`
  arguments in async functions, and generation fails for them
- **BREAKING** Fail generation when a `HashSet` element or `HashMap` key type isn't comparable in Go,
  i.e. it is or holds by value a `Vec`, bytes, `HashMap` or `HashSet`. Most such bindings didn't
  compile, a key that is an enum with fields compiled and panicked at runtime
- Pass `&[u8]` / `[ByRef] bytes` arguments to Rust without copying (as `ForeignBytes`)
- Add `HashSet<T>` support, mapped to `map[T]struct{}`
- Support `Box<T>` and recursive enums and records
- Add the `exclude` config option to leave functions, types, constructors and methods out of the bindings
- Support foreign-only trait interfaces (`#[uniffi::export(foreign)]`)
- Fix enums with explicit discriminants (`#[repr(u8)] enum E { A = 3 }`) passing the discriminant
  across the FFI instead of the variant index

### v0.7.1+v0.31.0
- Fix async error propagation for RustBuffer-backed Go returns

### v0.7.0+v0.31.0
- **BREAKING** Upgrade to `uniffi-rs` v0.31.0
- **BREAKING** Bump MSRV to 1.87
- Adapt binding loading to UniFFI's `BindgenLoader` / `BindgenPaths` APIs
- Normalize callback symbol names for full `module_path` values in UniFFI 0.31
- Add generated methods for records and enums

### v0.6.0+v0.30.0
- **BREAKING** Upgrade to `uniffi-rs` v0.30.0
- Update object handles to match `uniffi`'s `uint64` FFI representation
- Adapt generated bindings for `uniffi` v0.30.0 API changes, including async helpers and callback interfaces

### v0.5.0+v0.29.5
- **BREAKING** Upgrade to `uniffi-rs` v0.29.5
- **BREAKING** Bump MSRV to 1.85
- Fix external types not working across packages
- Fix the handling of object types in external types
- Fix typed nils being returned instead of untyped nils when there are no errors

### v0.4.0+v0.28.3
- **BREAKING** Rework errors to avoid interface nil trap
  - Errors are now returned as generic error
- Fix panic when reading empty string or bytes

### v0.3.0+v0.28.3

- **BREAKING** Upgrade to v0.28.3
  - Support for new WithForeign Traits
  - Support for objects as Error
  - Support for Async Traits
  - All uniffi traits for objects get generated methods (String, DebugString, Hash, Eq, Ne)
  - #[repr(x)] Now represented more closely to underlying data
  - Support for Tuple Enums and Erros added
- **BREAKING** Error's are now returned as concreate types,
not an error interface. For convenience all error types have AsError
to simplify convertion, avoiding footgun of treating nil pointer as non nil
error interface
- **BREAKING** Dropped support for ExternalTypes


----

### v0.2.2+v0.25.0

- Fix multiple async packages not working together [#45](https://github.com/NordSecurity/uniffi-bindgen-go/issues/45).
- Add package name to `RustBufferI` if it needs it [#43](https://github.com/NordSecurity/uniffi-bindgen-go/issues/43).
- Fix several issues with the error interface [#36](https://github.com/NordSecurity/uniffi-bindgen-go/issues/36).
- Cleanup callback code.

### v0.2.1+v0.25.0

- Fix generated code when `error` field name is used in an associated error variant
- Implement docstrings

### v0.2.0+v0.25.0

- **BREAKING**: Update to uniffi 0.25.0.
- **IMPORTANT**: Fix race condition in callback handling code [#28](https://github.com/NordSecurity/uniffi-bindgen-go/issues/28).
- Implement `--library-mode` command line option.
- Implement async functions and methods.
- implement foreign executor.
- Implement `bytes` type.
- Implement external types.
- Fix incorrect code emitted for all caps acronyms in objects and callbacks, e.g. `HTTPClient`.

----

### v0.1.5+v0.23.0

- **IMPORTANT**: Fix memory leak for all strings being read from FFI.

### v0.1.4+v0.23.0

- Fix typo in generated Go bindings for associated enum case with no fields.

### v0.1.3+v0.23.0

- Closing generated binding file before formatting.
- Removed unnecessery import from EnumTemplate.go.

### v0.1.2+v0.23.0

- Fix 0.1 release to be compatible with mozilla/uniffi-rs 0.23.0 after docstring changes.

### v0.1.1+v0.23.0

- Changed callback return type to `C.uint64_t`.

### v0.1.0+v0.23.0

- Updated version tag pattern.

----
