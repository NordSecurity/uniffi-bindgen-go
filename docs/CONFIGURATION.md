# Configuration options

Go bindings are configured in the `bindings.go` section of a crate's `uniffi.toml`, which lives
next to the crate's `Cargo.toml`:
```toml
[bindings.go]
package_name = "mypackage"
```

Settings can also be passed with the `--config` argument, which takes a UniFFI
[global config file](https://github.com/mozilla/uniffi-rs/blob/v0.32.2/docs/manual/src/configuration.md#global-configuration):
```bash
uniffi-bindgen-go path/to/libmycrate.so --config path/to/global.toml
```
```toml
# Fallback values for every crate. A crate's own uniffi.toml overrides these.
[defaults.bindings.go]
go_mod = "example.com/myproject/bindings"

# Overrides for the crate `my_crate`. These win over that crate's own uniffi.toml.
[crates.my_crate.bindings.go]
package_name = "mycrate"

# Optional: the directory of each crate (the one holding its uniffi.toml and src/*.udl),
# relative to this file. Use it for crates that `cargo metadata` can't locate from the
# current directory. An entry here also wins over the location `cargo metadata` reports.
[crate-roots]
my_crate = "../my_crate"
```

Settings are merged per key, so a crate can take `go_mod` from `[defaults]`, other settings from
its own `uniffi.toml` and `package_name` from `[crates.my_crate]`. Crate names are written with
underscores, as in Rust code (`my_crate`, not `my-crate`).

## Migrating from v0.7.x and older

Before v0.8.0 (UniFFI v0.32), `--config` took a flat file with the same layout as a
`uniffi.toml`, merged on top of every crate's own config. Such files are now rejected with an
error, and so are partly migrated ones: `[defaults]`, `[crates]` and `[crate-roots]` are the only
top-level sections allowed. Move their contents under `[crates.<crate_name>]` to keep them taking
precedence over the crate's `uniffi.toml`, or under `[defaults]` if they only provide defaults:
`[bindings.go]` becomes `[crates.<crate_name>.bindings.go]` or `[defaults.bindings.go]`.

## Options

- `package_name` - override the go package name.

- `custom_types` - properties for custom type defined in UDL with `[Custom] typedef string Url;`.
    ```toml
    # Represent URL as a native Go `url.Url`. The underlying type of URL is a string.
    imports = ["net/url"]
    type_name = "url.URL"
    into_custom = """u, err := url.Parse({})
        if err != nil {
             panic(err)
        }
        return *u
    """
    from_custom = "{}.String()"
    ```

    - `imports` (optional) - any imports required to satisfy this type.

    - `type_name` (optional) - the name to represent the type in generated bindings. Default is the
        type alias name from UDL, e.g. `Url`.

    - `into_custom` (required) - an expression to convert from the underlying type into custom type. `{}` will
        will be expanded into variable containing the underlying value. The expression is used in a
        return statement, i.e. `return <expression(value)>;`.

    - `from_custom` (required) - an expression to convert from the custom type into underlying type. `{}` will
        will be expanded into variable containing the custom value. The expression is used in a
        return statement, i.e. `return <expression(value);>`.

- `go_mod` (optional) - Specify the go module for the final package, used as imports source for external types.

- `c_module_filename`(optional) - override the name of the `C` module (`.h` and `.c`)

- `exclude` (optional) - items to leave out of the generated bindings. Entries name a top-level
    function (`my_function`), a type (`MyRecord`, `MyEnum`, `MyObject`, `MyCallbackInterface`), or a
    constructor or method of a type (`MyObject.my_method`). Use the names the items are exported
    under, i.e. the `#[uniffi(name = ...)]` value if there is one. Methods of callback interfaces
    and of traits that can be implemented in Go can't be excluded.
    ```toml
    [bindings.go]
    exclude = ["internal_helper", "MyObject.debug_dump"]
    ```
