/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

//! `HashMap<K, V>` is generated as `map[K]V` and `HashSet<T>` as `map[T]struct{}`, and Go map keys
//! must be comparable. Reject key and element types whose Go representation isn't, rather than
//! generating Go code that doesn't compile (or, for enums with fields, panics at runtime).

use std::collections::BTreeSet;

use anyhow::{bail, Result};
use uniffi_bindgen::{
    interface::{AsType, Field, Type},
    ComponentInterface,
};

use super::{Config, GoCodeOracle};

pub fn check_map_keys(config: &Config, ci: &ComponentInterface) -> Result<()> {
    let problems: BTreeSet<String> = super::known_types(ci)
        .iter()
        .filter_map(|ty| {
            let (kind, key) = match ty {
                Type::Set { inner_type } => ("HashSet element", inner_type),
                Type::Map { key_type, .. } => ("HashMap key", key_type),
                _ => return None,
            };
            let reason = non_comparable(key, config, ci, &mut BTreeSet::new())?;
            Some(format!("  - {kind} in `{}`: {reason}", go_type(ty, ci)))
        })
        .collect();

    if problems.is_empty() {
        return Ok(());
    }
    bail!(
        "cannot generate Go bindings for `{}`: Go map keys must be comparable\n{}\n\
        Go slices and maps aren't comparable, and neither are structs that contain them. \
        For an enum with fields the Go code compiles, but panics at runtime when such a value is \
        hashed. Use a `Vec` instead of a `HashSet` or `HashMap` for these types in the exported \
        Rust API.",
        ci.namespace(),
        problems.into_iter().collect::<Vec<_>>().join("\n"),
    )
}

/// Why Go can't use values of `ty` as map keys, or `None` if it can.
///
/// `seen` holds the records and enums already being checked, which stops recursive types from
/// looping forever.
fn non_comparable(
    ty: &Type,
    config: &Config,
    ci: &ComponentInterface,
    seen: &mut BTreeSet<Type>,
) -> Option<String> {
    match ty {
        Type::Bytes | Type::Sequence { .. } => {
            Some(format!("Go type `{}` is a slice", go_type(ty, ci)))
        }
        Type::Map { .. } | Type::Set { .. } => {
            Some(format!("Go type `{}` is a map", go_type(ty, ci)))
        }
        Type::Box { inner_type } => non_comparable(inner_type, config, ci, seen),
        Type::Custom { name, builtin, .. } => {
            // A configured custom type can be any Go type, so leave it to the Go compiler. A
            // custom type of another crate is configured by that crate, which isn't known here.
            if ci.is_external(ty) || config.custom_types.contains_key(name) {
                return None;
            }
            non_comparable(builtin, config, ci, seen)
                .map(|reason| format!("custom type `{name}`: {reason}"))
        }
        Type::Record { name, .. } => {
            if !seen.insert(ty.clone()) {
                return None;
            }
            let record = defining_ci(ty, ci)?.get_record_definition(name)?;
            first_non_comparable_field(record.fields(), config, ci, seen)
                .map(|(field, reason)| format!("field `{name}.{field}`: {reason}"))
        }
        Type::Enum { name, .. } => {
            // Errors are generated as pointers.
            if ci.is_name_used_as_error(name) || !seen.insert(ty.clone()) {
                return None;
            }
            let enum_ = defining_ci(ty, ci)?.get_enum_definition(name)?;
            enum_.variants().iter().find_map(|variant| {
                first_non_comparable_field(variant.fields(), config, ci, seen).map(
                    |(field, reason)| {
                        format!(
                            "variant `{name}::{}` field `{field}`: {reason}",
                            variant.name()
                        )
                    },
                )
            })
        }
        // Numbers, booleans, strings, `time.Time` and `time.Duration`, and the pointers and
        // interfaces generated for optionals, objects and callback interfaces.
        _ => None,
    }
}

/// The interface of the crate that defines `ty`: `ci` itself, or for a type of another crate
/// that crate's interface, if it is loaded.
fn defining_ci<'a>(ty: &Type, ci: &'a ComponentInterface) -> Option<&'a ComponentInterface> {
    if ci.is_external(ty) {
        ci.find_component_interface(ty.crate_name()?)
    } else {
        Some(ci)
    }
}

fn first_non_comparable_field(
    fields: &[Field],
    config: &Config,
    ci: &ComponentInterface,
    seen: &mut BTreeSet<Type>,
) -> Option<(String, String)> {
    fields.iter().enumerate().find_map(|(i, field)| {
        let reason = non_comparable(&field.as_type(), config, ci, seen)?;
        let name = match field.name() {
            "" => i.to_string(),
            name => name.to_string(),
        };
        Some((name, reason))
    })
}

fn go_type(ty: &Type, ci: &ComponentInterface) -> String {
    GoCodeOracle.find(ty, ci).type_label(ci)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen_go::{test_utils, CustomTypeConfig};
    use uniffi_meta::{
        CustomTypeMetadata, EnumMetadata, EnumShape, FieldMetadata, FnMetadata, FnParamMetadata,
        Metadata, NamespaceMetadata, ObjectImpl, ObjectMetadata, RecordMetadata, VariantMetadata,
    };

    const MODULE: &str = "keys";
    const LIB: &str = "lib";
    const NOT_LOADED: &str = "not_loaded";

    fn check(items: impl IntoIterator<Item = Metadata>) -> Result<()> {
        check_with(&Config::default(), items)
    }

    fn check_with(config: &Config, items: impl IntoIterator<Item = Metadata>) -> Result<()> {
        check_map_keys(config, &test_utils::component_interface(MODULE, items))
    }

    /// Checks `items`, which can use the records and enums that `lib_items` holds as types of
    /// the `lib` crate.
    fn check_with_lib(
        lib_items: impl IntoIterator<Item = Metadata>,
        items: impl IntoIterator<Item = Metadata>,
    ) -> Result<()> {
        let module_path = LIB.to_string();
        let lib_items = lib_items.into_iter().map(|item| match item {
            Metadata::Record(meta) => Metadata::Record(RecordMetadata {
                module_path: module_path.clone(),
                ..meta
            }),
            Metadata::Enum(meta) => Metadata::Enum(EnumMetadata {
                module_path: module_path.clone(),
                ..meta
            }),
            other => other,
        });
        let namespace = |name: &str| NamespaceMetadata {
            crate_name: name.into(),
            name: name.into(),
        };

        let mut ci = test_utils::component_interface(MODULE, items);
        ci.set_crate_to_namespace_map(
            [MODULE, LIB, NOT_LOADED]
                .map(|name| (name.to_string(), namespace(name)))
                .into(),
        );
        ci.set_all_component_interfaces(vec![test_utils::component_interface(LIB, lib_items)]);
        check_map_keys(&Config::default(), &ci)
    }

    fn func(name: &str, arg: Type) -> Metadata {
        func_throwing(name, arg, None)
    }

    fn func_throwing(name: &str, arg: Type, throws: Option<Type>) -> Metadata {
        Metadata::Func(FnMetadata {
            module_path: MODULE.into(),
            name: name.into(),
            orig_name: None,
            is_async: false,
            inputs: vec![FnParamMetadata::simple("arg", arg)],
            return_type: None,
            throws,
            checksum: None,
            docstring: None,
        })
    }

    fn field(name: &str, ty: Type) -> FieldMetadata {
        FieldMetadata {
            name: name.into(),
            orig_name: None,
            ty,
            default: None,
            docstring: None,
        }
    }

    fn record(name: &str, fields: Vec<FieldMetadata>) -> Metadata {
        Metadata::Record(RecordMetadata {
            module_path: MODULE.into(),
            name: name.into(),
            orig_name: None,
            remote: false,
            fields,
            docstring: None,
        })
    }

    fn enum_(name: &str, variants: Vec<(&str, Vec<FieldMetadata>)>) -> Metadata {
        Metadata::Enum(EnumMetadata {
            module_path: MODULE.into(),
            name: name.into(),
            orig_name: None,
            shape: EnumShape::Enum,
            remote: false,
            variants: variants
                .into_iter()
                .map(|(name, fields)| VariantMetadata {
                    name: name.into(),
                    orig_name: None,
                    discr: None,
                    fields,
                    docstring: None,
                })
                .collect(),
            discr_type: None,
            non_exhaustive: false,
            docstring: None,
        })
    }

    fn set(inner: Type) -> Type {
        Type::Set {
            inner_type: Box::new(inner),
        }
    }

    fn map(key: Type, value: Type) -> Type {
        Type::Map {
            key_type: Box::new(key),
            value_type: Box::new(value),
        }
    }

    fn named(name: &str, record: bool) -> Type {
        named_in(MODULE, name, record)
    }

    fn named_in(module_path: &str, name: &str, record: bool) -> Type {
        let (module_path, name) = (module_path.to_string(), name.to_string());
        if record {
            Type::Record { module_path, name }
        } else {
            Type::Enum { module_path, name }
        }
    }

    fn boxed(inner: Type) -> Type {
        Type::Box {
            inner_type: Box::new(inner),
        }
    }

    fn optional(inner: Type) -> Type {
        Type::Optional {
            inner_type: Box::new(inner),
        }
    }

    fn sequence(inner: Type) -> Type {
        Type::Sequence {
            inner_type: Box::new(inner),
        }
    }

    fn custom(builtin: Type) -> (Metadata, Type) {
        let metadata = Metadata::CustomType(CustomTypeMetadata {
            module_path: MODULE.into(),
            name: "Custom".into(),
            orig_name: None,
            builtin: builtin.clone(),
            docstring: None,
        });
        let ty = Type::Custom {
            module_path: MODULE.into(),
            name: "Custom".into(),
            builtin: Box::new(builtin),
        };
        (metadata, ty)
    }

    #[test]
    fn accepts_comparable_keys() {
        check([
            func("strings", set(Type::String)),
            func("bytes_values", map(Type::UInt32, Type::Bytes)),
            // Optionals are pointers, which Go compares by address.
            func("optional", set(optional(Type::Bytes))),
            record(
                "Point",
                vec![
                    field("x", Type::Int32),
                    field("label", optional(Type::Bytes)),
                ],
            ),
            func("points", set(named("Point", true))),
            enum_("Color", vec![("Red", vec![]), ("Green", vec![])]),
            func("colors", set(named("Color", false))),
            enum_(
                "Expr",
                vec![
                    ("Lit", vec![field("value", Type::Int64)]),
                    ("Neg", vec![field("inner", boxed(named("Expr", false)))]),
                ],
            ),
            func("exprs", set(named("Expr", false))),
            func("times", map(Type::Timestamp, Type::Duration)),
            Metadata::Object(ObjectMetadata {
                module_path: MODULE.into(),
                name: "Obj".into(),
                orig_name: None,
                remote: false,
                imp: ObjectImpl::Struct,
                docstring: None,
            }),
            func(
                "objects",
                set(Type::Object {
                    module_path: MODULE.into(),
                    name: "Obj".into(),
                    imp: ObjectImpl::Struct,
                }),
            ),
        ])
        .unwrap();
    }

    #[test]
    fn accepts_errors_as_keys() {
        let Metadata::Enum(mut error) =
            enum_("MyError", vec![("Bad", vec![field("data", Type::Bytes)])])
        else {
            unreachable!()
        };
        error.shape = EnumShape::Error { flat: false };
        check([
            Metadata::Enum(error),
            func_throwing(
                "fail",
                set(named("MyError", false)),
                Some(named("MyError", false)),
            ),
        ])
        .unwrap();
    }

    #[test]
    fn custom_types_follow_their_builtin_unless_configured() {
        let (metadata, ty) = custom(Type::String);
        check([metadata, func("customs", set(ty))]).unwrap();

        let (metadata, ty) = custom(Type::Bytes);
        let items = [metadata, func("customs", set(ty))];
        let err = check(items.clone()).unwrap_err().to_string();
        assert!(err.contains(
            "HashSet element in `map[Custom]struct{}`: custom type `Custom`: \
            Go type `[]byte` is a slice"
        ));

        let config = Config {
            custom_types: [("Custom".to_string(), CustomTypeConfig::default())].into(),
            ..Default::default()
        };
        check_with(&config, items).unwrap();
    }

    #[test]
    fn rejects_keys_of_maps_nested_in_a_boxed_compound() {
        let err = check([func(
            "boxed",
            boxed(sequence(map(Type::Bytes, Type::UInt32))),
        )])
        .unwrap_err()
        .to_string();
        assert!(err.contains("HashMap key in `map[[]byte]uint32`: Go type `[]byte` is a slice"));
    }

    #[test]
    fn rejects_slice_and_map_keys() {
        let err = check([
            func("bytes", set(Type::Bytes)),
            func("lists", map(sequence(Type::String), Type::String)),
            func("nested", set(set(Type::String))),
        ])
        .unwrap_err()
        .to_string();
        assert!(
            err.contains("HashSet element in `map[[]byte]struct{}`: Go type `[]byte` is a slice")
        );
        assert!(err.contains("HashMap key in `map[[]string]string`: Go type `[]string` is a slice"));
        assert!(err.contains("HashSet element in `map[map[string]struct{}]struct{}`: Go type `map[string]struct{}` is a map"));
    }

    #[test]
    fn rejects_records_containing_slices() {
        let err = check([
            record("Inner", vec![field("data", Type::Bytes)]),
            record(
                "Outer",
                vec![
                    field("id", Type::UInt8),
                    field("inner", named("Inner", true)),
                ],
            ),
            func("outers", set(named("Outer", true))),
        ])
        .unwrap_err()
        .to_string();
        assert!(err.contains(
            "HashSet element in `map[Outer]struct{}`: field `Outer.inner`: \
            field `Inner.data`: Go type `[]byte` is a slice"
        ));
    }

    #[test]
    fn accepts_comparable_and_unknown_types_of_other_crates() {
        check_with_lib(
            [record("Point", vec![field("x", Type::Int32)])],
            [
                func("points", set(named_in(LIB, "Point", true))),
                // There is no definition to check.
                func("blobs", set(named_in(NOT_LOADED, "Blob", true))),
                // The `lib` crate may have configured it as any Go type.
                func(
                    "handles",
                    set(Type::Custom {
                        module_path: LIB.into(),
                        name: "Handle".into(),
                        builtin: Box::new(Type::Bytes),
                    }),
                ),
            ],
        )
        .unwrap();
    }

    #[test]
    fn rejects_records_and_enums_of_other_crates() {
        let lib_items = [
            record("Inner", vec![field("data", Type::Bytes)]),
            record("Outer", vec![field("inner", named_in(LIB, "Inner", true))]),
            enum_(
                "Shape",
                vec![
                    ("Dot", vec![]),
                    ("Polygon", vec![field("points", sequence(Type::Int32))]),
                ],
            ),
        ];
        let err = check_with_lib(
            lib_items,
            [
                func("outers", set(named_in(LIB, "Outer", true))),
                func("shapes", map(named_in(LIB, "Shape", false), Type::String)),
            ],
        )
        .unwrap_err()
        .to_string();
        assert!(
            err.contains(
                "HashSet element in `map[lib.Outer]struct{}`: field `Outer.inner`: \
                field `Inner.data`: Go type `[]byte` is a slice"
            ),
            "{err}"
        );
        assert!(
            err.contains(
                "HashMap key in `map[lib.Shape]string`: variant `Shape::Polygon` field `points`: \
                Go type `[]int32` is a slice"
            ),
            "{err}"
        );
    }

    #[test]
    fn rejects_enums_with_slice_fields() {
        let err = check([
            enum_(
                "Shape",
                vec![
                    ("Dot", vec![]),
                    ("Group", vec![field("parts", boxed(named("Shape", false)))]),
                    ("Polygon", vec![field("", sequence(Type::Int32))]),
                ],
            ),
            func("shapes", map(named("Shape", false), Type::String)),
        ])
        .unwrap_err()
        .to_string();
        assert!(err.contains(
            "HashMap key in `map[Shape]string`: variant `Shape::Polygon` field `0`: \
            Go type `[]int32` is a slice"
        ));
    }
}
