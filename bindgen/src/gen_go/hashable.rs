/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

use uniffi_bindgen::{
    interface::{AsType, Field, Type},
    ComponentInterface,
};

use super::{Config, GoCodeOracle};

/// Says why Go can't use a value of type `ty` as a map key. `None` when it can, or when the
/// generator can't tell.
///
/// Slices and maps can't be map keys, and neither can a struct that holds one: the generated
/// code doesn't compile. A data-carrying enum is an interface, which always compiles as a map
/// key and panics at runtime when the variant struct inside it holds a slice or a map.
///
/// Optionals, objects and errors are pointers, which Go hashes by address, so they always pass.
/// So do the types whose Go definition isn't known here: external types, custom types with a
/// configured Go type, and trait and callback interfaces implemented in Go.
pub(super) fn unhashable_reason(
    ty: &Type,
    ci: &ComponentInterface,
    config: &Config,
) -> Option<String> {
    reason(ty, ci, config, &mut Vec::new())
}

/// `visiting` holds the names of the records and enums being checked, to stop at recursive types.
fn reason(
    ty: &Type,
    ci: &ComponentInterface,
    config: &Config,
    visiting: &mut Vec<String>,
) -> Option<String> {
    if ci.is_external(ty) {
        return None;
    }
    let label = || GoCodeOracle.find(ty, ci).type_label(ci);
    match ty {
        Type::Bytes | Type::Sequence { .. } => Some(format!("`{}` is a slice", label())),
        Type::Map { .. } | Type::Set { .. } => Some(format!("`{}` is a map", label())),
        Type::Box { inner_type } => reason(inner_type, ci, config, visiting),
        Type::Custom { name, builtin, .. } if !config.custom_types.contains_key(name) => {
            reason(builtin, ci, config, visiting)
        }
        Type::Record { name, .. } if !visiting.contains(name) => {
            let record = ci.get_record_definition(name)?;
            visiting.push(name.clone());
            let found = fields_reason(name, record.fields(), ci, config, visiting);
            visiting.pop();
            found
        }
        // An enum used as an error is passed around as a pointer.
        Type::Enum { name, .. } if !visiting.contains(name) && !ci.is_name_used_as_error(name) => {
            let enum_ = ci.get_enum_definition(name)?;
            visiting.push(name.clone());
            let found = enum_.variants().iter().find_map(|variant| {
                let owner = format!("{name}::{}", variant.name());
                fields_reason(&owner, variant.fields(), ci, config, visiting)
            });
            visiting.pop();
            found
        }
        _ => None,
    }
}

fn fields_reason(
    owner: &str,
    fields: &[Field],
    ci: &ComponentInterface,
    config: &Config,
    visiting: &mut Vec<String>,
) -> Option<String> {
    fields.iter().enumerate().find_map(|(index, field)| {
        let inner = reason(&field.as_type(), ci, config, visiting)?;
        // The fields of a tuple variant have no names.
        let name = match field.name() {
            "" => index.to_string(),
            name => name.to_string(),
        };
        Some(format!("field `{name}` of `{owner}`: {inner}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen_go::CustomTypeConfig;
    use uniffi_meta::{
        EnumMetadata, EnumShape, FieldMetadata, FnMetadata, Metadata, MetadataGroup,
        NamespaceMetadata, ObjectImpl, RecordMetadata, VariantMetadata,
    };

    const CRATE: &str = "fixture";

    fn ci(items: impl IntoIterator<Item = Metadata>) -> ComponentInterface {
        let mut group = MetadataGroup {
            namespace: NamespaceMetadata {
                crate_name: CRATE.into(),
                name: CRATE.into(),
            },
            namespace_docstring: None,
            items: Default::default(),
        };
        for item in items {
            group.add_item(item);
        }
        ComponentInterface::from_metadata(group).unwrap()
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
            module_path: CRATE.into(),
            name: name.into(),
            orig_name: None,
            remote: false,
            fields,
            docstring: None,
        })
    }

    fn variant(name: &str, fields: Vec<FieldMetadata>) -> VariantMetadata {
        VariantMetadata {
            name: name.into(),
            orig_name: None,
            discr: None,
            fields,
            docstring: None,
        }
    }

    fn enum_(name: &str, shape: EnumShape, variants: Vec<VariantMetadata>) -> Metadata {
        Metadata::Enum(EnumMetadata {
            module_path: CRATE.into(),
            name: name.into(),
            orig_name: None,
            shape,
            remote: false,
            variants,
            discr_type: None,
            non_exhaustive: false,
            docstring: None,
        })
    }

    fn record_ty(name: &str) -> Type {
        Type::Record {
            module_path: CRATE.into(),
            name: name.into(),
        }
    }

    fn enum_ty(name: &str) -> Type {
        Type::Enum {
            module_path: CRATE.into(),
            name: name.into(),
        }
    }

    fn sequence(inner: Type) -> Type {
        Type::Sequence {
            inner_type: Box::new(inner),
        }
    }

    fn boxed(inner: Type) -> Type {
        Type::Box {
            inner_type: Box::new(inner),
        }
    }

    fn check(ty: &Type, ci: &ComponentInterface) -> Option<String> {
        unhashable_reason(ty, ci, &Config::default())
    }

    #[test]
    fn scalars_and_pointers_are_hashable() {
        let ci = ci([]);
        let hashable = [
            Type::UInt8,
            Type::Float64,
            Type::Boolean,
            Type::String,
            Type::Timestamp,
            Type::Duration,
            Type::Object {
                module_path: CRATE.into(),
                name: "Obj".into(),
                imp: ObjectImpl::Struct,
            },
            // `*[]uint32`
            Type::Optional {
                inner_type: Box::new(sequence(Type::UInt32)),
            },
        ];
        for ty in hashable {
            assert_eq!(check(&ty, &ci), None, "{ty:?}");
        }
    }

    #[test]
    fn slices_and_maps_are_not_hashable() {
        let ci = ci([]);
        let set = Type::Set {
            inner_type: Box::new(Type::String),
        };
        let map = Type::Map {
            key_type: Box::new(Type::String),
            value_type: Box::new(Type::UInt32),
        };
        let cases = [
            (Type::Bytes, "`[]byte` is a slice"),
            (sequence(Type::UInt32), "`[]uint32` is a slice"),
            (boxed(sequence(Type::UInt32)), "`[]uint32` is a slice"),
            (set, "`map[string]struct{}` is a map"),
            (map, "`map[string]uint32` is a map"),
        ];
        for (ty, expected) in cases {
            assert_eq!(check(&ty, &ci).as_deref(), Some(expected), "{ty:?}");
        }
    }

    #[test]
    fn records_are_hashable_when_all_their_fields_are() {
        let ci = ci([
            record("Point", vec![field("x", Type::Int32)]),
            record("Inner", vec![field("data", Type::Bytes)]),
            record(
                "Outer",
                vec![
                    field("point", record_ty("Point")),
                    field("inner", record_ty("Inner")),
                ],
            ),
        ]);

        assert_eq!(check(&record_ty("Point"), &ci), None);
        assert_eq!(
            check(&record_ty("Outer"), &ci).as_deref(),
            Some("field `inner` of `Outer`: field `data` of `Inner`: `[]byte` is a slice")
        );
    }

    #[test]
    fn enums_are_hashable_when_all_their_variants_are() {
        let ci = ci([
            enum_(
                "Flat",
                EnumShape::Enum,
                vec![variant("A", vec![]), variant("B", vec![])],
            ),
            enum_(
                "Plain",
                EnumShape::Enum,
                vec![variant("A", vec![field("id", Type::UInt32)])],
            ),
            enum_(
                "Shape",
                EnumShape::Enum,
                vec![
                    variant("Dot", vec![]),
                    variant("Poly", vec![field("", sequence(Type::UInt32))]),
                ],
            ),
        ]);

        assert_eq!(check(&enum_ty("Flat"), &ci), None);
        assert_eq!(check(&enum_ty("Plain"), &ci), None);
        assert_eq!(
            check(&enum_ty("Shape"), &ci).as_deref(),
            Some("field `0` of `Shape::Poly`: `[]uint32` is a slice")
        );
    }

    #[test]
    fn recursive_types_terminate() {
        let ci = ci([
            enum_(
                "Tree",
                EnumShape::Enum,
                vec![
                    variant("Leaf", vec![field("", Type::UInt32)]),
                    variant("Node", vec![field("", boxed(enum_ty("Tree")))]),
                ],
            ),
            enum_(
                "Expr",
                EnumShape::Enum,
                vec![
                    variant("Neg", vec![field("", boxed(enum_ty("Expr")))]),
                    variant("Sum", vec![field("", sequence(enum_ty("Expr")))]),
                ],
            ),
        ]);

        assert_eq!(check(&enum_ty("Tree"), &ci), None);
        assert_eq!(
            check(&enum_ty("Expr"), &ci).as_deref(),
            Some("field `0` of `Expr::Sum`: `[]Expr` is a slice")
        );
    }

    #[test]
    fn errors_are_hashable_pointers() {
        let error = enum_ty("MyError");
        let ci = ci([
            enum_(
                "MyError",
                EnumShape::Error { flat: false },
                vec![variant("Bad", vec![field("data", Type::Bytes)])],
            ),
            Metadata::Func(FnMetadata {
                module_path: CRATE.into(),
                name: "fail".into(),
                orig_name: None,
                is_async: false,
                inputs: vec![],
                return_type: None,
                throws: Some(error.clone()),
                checksum: None,
                docstring: None,
            }),
        ]);

        assert_eq!(check(&error, &ci), None);
    }

    #[test]
    fn custom_types_follow_their_builtin_unless_configured() {
        let ci = ci([]);
        let custom = |builtin: Type| Type::Custom {
            module_path: CRATE.into(),
            name: "Custom".into(),
            builtin: Box::new(builtin),
        };

        assert_eq!(check(&custom(Type::String), &ci), None);
        assert_eq!(
            check(&custom(Type::Bytes), &ci).as_deref(),
            Some("`[]byte` is a slice")
        );

        // The configured Go type is opaque to the generator.
        let config = Config {
            custom_types: [("Custom".to_string(), CustomTypeConfig::default())].into(),
            ..Default::default()
        };
        assert_eq!(unhashable_reason(&custom(Type::Bytes), &ci, &config), None);
    }
}
