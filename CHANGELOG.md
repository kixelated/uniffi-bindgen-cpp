#### v0.11.0-kixelated.9+v0.32.2

----
- Core: Copy `bytes` in bulk instead of one stream operation per byte, and fail on a negative
  length, a truncated buffer, or more than `INT32_MAX` bytes, which were read or written as garbage

#### v0.11.0-kixelated.8+v0.32.2

----
- C: Render an object's exported traits (`Display`, `Debug`, `Eq`, `Hash`, `Ord`) as functions
  named like the C++ binding's methods, which the backend refused before

#### v0.11.0-kixelated.7+v0.32.2

----
- C: Render `Duration` as `<namespace>_duration`, an `int64_t` count of nanoseconds like the C++
  binding's
- Core: Fail on a negative `Duration`, which reached Rust as a huge one, and on one from Rust
  longer than `std::chrono::nanoseconds` holds, which overflowed

#### v0.11.0-kixelated.6+v0.32.2

----
- Core: Add the `strip_function_prefix` option, which drops a prefix from top-level function names
  (`foo_connect` becomes `connect`)

#### v0.11.0-kixelated.5+v0.32.2

----
- **BREAKING** Core: `error_style = "expected"` always uses the bundled `tl::expected`, never
  `std::expected`, so bindings built at one C++ standard link with code built at another. With
  exceptions disabled, `value()` on an error now aborts with a message instead of being undefined
- Core: Add the `strip_type_prefix` option, which drops a prefix from type names
  (`FooClient` becomes `Client`)

#### v0.11.0-kixelated.4+v0.32.2

----
- C: Add `--lang c`, which generates a C11 header and its C++ implementation over the
  expected-style C++ bindings: owned structs with `_free` functions, errors returned as values,
  and async calls that take a callback and return a cancelling task, run on a pluggable dispatcher
- Core: Escape string literal defaults, which broke the build when they held a quote or backslash

#### v0.11.0-kixelated.3+v0.32.2

----
- Core: End every generated file with a newline, so consumers building with
  `-Werror,-Wnewline-eof` (Xcode's defaults) compile them
- Core: Mark `uniffi::Future` `[[nodiscard]]`: discarding one cancels the call before it runs

#### v0.11.0-kixelated.2+v0.32.2

----
- Core: Render `Display` and `Debug` exported on an enum or an `error_style = "expected"` error
  (`#[uniffi::export(Display, Debug)]`) as `to_string()` and `to_debug_string()`, as objects
  already do

#### v0.11.0-kixelated.1+v0.32.2

----
- **BREAKING** Core: Update bindgen to UniFFI v0.32.2. UniFFI 0.32 changed its metadata encoding
  without a contract bump, so earlier generators cannot read a 0.32 library at all
- **BREAKING** Core: Minimum Rust version is 1.91, which UniFFI 0.32 requires
- Core: Treat `Box<T>` as a plain `T`; refuse `HashSet<T>` until it has a C++ mapping
- Core: Add the `error_style = "expected"` option, which returns `uniffi::expected<T, E>` instead
  of throwing, so the bindings build with exceptions disabled
- Core: Release a ready async result that nothing collects (a rejected or shut-down
  dispatcher), instead of leaking its buffer or object handle
- Core: Complete a foreign future as cancelled when Rust drops it, releasing the completion
  slot Rust allocated for it
- Carries LiveKit's async support: `uniffi::Future<T>` with `get`/`wait_for`/`cancel`/`then`,
  async callback interfaces, and a pluggable dispatcher

#### v0.9.0+v0.29.4

----
- Add support for external types

#### v0.8.1+v0.29.4

----
- Core: Fix optional compound type flattening not applying to default value assignment

#### v0.8.0+v0.29.4

----
- Core: Update bindgen to UniFFI v0.29.4

#### v0.7.4+v0.28.3

----
- Core: Expand the set of names for which `_` is appended to include few commonly used macros

#### v0.7.3+v0.28.3

----
- Core: Append `_` to field names which use c++ reserved keywords

#### v0.7.2+v0.28.3

----
- Core: Remove `_uniffi_internal` prefix from the `throw_underlying` function

#### v0.7.1+v0.28.3

----
- Core: Generate used code only in the scaffolding header

#### v0.7.0+v0.28.3

----
- Core: Update bindgen to UniFFI v0.28.3

#### v0.6.4+v0.25.0

----
- Core: Explicitly include `vector` in the generated wrapper header
- Core: Explicitly include `algorithm` in the generated wrapper header


#### v0.6.3+v0.25.0

----
- Core: Forward-declare non-flat uniffi enums #46
- Core: Fix invalid allocation_size code generation when dealing with empty records #45


#### v0.6.2+v0.25.0

----
- Core: Fix constructor argument ordering for `RustStream`
- Core: Fix topological sorting not taking into account structurally recursive types #43

#### v0.6.1+v0.25.0

----
- Core: Added header guard for internal FFI structs in scaffolding header

#### v0.6.0+v0.25.0

----
- Core: Added ability to customize enum variant naming styles
- Core: **BREAKING** Changed default enum variant naming style to `kEnumVariant`

#### v0.5.0+v0.25.0

----

- Core: **POTENTIALLY BREAKING** changed `timestamp` type from `time_point<system_clock>`, to `time_point<system_clock, nanoseconds>`


#### v0.4.2+v0.25.0

----

- Scaffolding: Add support for custom types
- Scaffolding: Allow multiple scaffolding implementations to exist in a compiled library/executable
- Scaffolding: Add support for errors
- Scaffolding: Add internal ref counts for object types
- Scaffolding: Add support for associated enums
- Core: Change the underlying type of `RustStream` and `RustStreamBuffer` to `char` from `uint8_t`

#### v0.4.1+v0.25.0

----

- Scaffolding: Decorate public functions with `__declspec(dllexport)` under Windows and `__attribute__((visibility("default")))` on other platforms
- Core: Make complex function arguments be passed by `const&` for non-callback functions
- Core: Write enums based on variant instead of casting to uint during conversion

#### v0.4.0+v0.25.0

----

- Add experimental C++ scaffolding generation option

#### v0.3.0+v0.25.0

----

- Dereference optional objects in the generated bindings
- **IMPORTANT**: Fix callback code generation

#### v0.2.2+v0.25.0

----

- Implement checksum verifition for the generated bindings.


#### v0.2.1+v0.25.0

----

- Fix incorrect macro invocation in object bindings.

#### v0.2.0+v0.25.0

----

- Move bindgen config under the `bindings.cpp` section in the config.
- Add virtual destructors to callback and error abstract classes.
- Implement destructors for objects.
- Wrap objects in `std::shared_ptr` instead of `std::unique_ptr`.
- Expose access to complex enum variants in the generated bindings.
- Add docstrings to the generated bindings.
- Remove assignment operators and copy constructors for objects to prevent misuse.
- Add generated trait methods (Display, Debug, Eq, Hash) from Rust in ojbects.
- Add support for custom types.

### v0.1.0+v0.25.0

----

- Initial release.
