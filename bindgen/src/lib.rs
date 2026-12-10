/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

pub mod gen_go;

use anyhow::Context;
use camino::{Utf8Path, Utf8PathBuf};
use clap::Parser;
use fs_err::{self as fs};
use gen_go::generate_go_bindings;
use serde::{Deserialize, Serialize};
use std::process::Command;
use uniffi_bindgen::{BindgenLoader, BindgenPaths, Component, GenerationSettings, GlobalConfig};
use uniffi_meta::{Metadata, MetadataGroupMap, Type};

#[derive(Parser)]
#[clap(name = "uniffi-bindgen")]
#[clap(version = clap::crate_version!())]
#[clap(propagate_version = true)]
struct Cli {
    /// Directory in which to write generated files. Default is same folder as .udl file.
    #[clap(long, short)]
    out_dir: Option<Utf8PathBuf>,

    /// Do not try to format the generated bindings.
    #[clap(long, short)]
    no_format: bool,

    /// Path to an optional UniFFI global config file.
    ///
    /// `[defaults]` provides fallback values that each crate's own `uniffi.toml` overrides,
    /// `[crates.<name>]` overrides that crate's `uniffi.toml`, and `[crate-roots]` maps crate
    /// names to their source directories. See docs/CONFIGURATION.md.
    #[clap(long, short)]
    config: Option<Utf8PathBuf>,

    /// Compatibility flag for older invocations.
    ///
    /// UniFFI auto-detects whether `source` is a UDL file or a library.
    #[clap(long = "library")]
    library_mode: bool,

    /// Filter generated bindings to a single crate.
    #[clap(long = "crate")]
    crate_name: Option<String>,

    /// Path to the UDL file or compiled Rust library.
    source: Utf8PathBuf,
}

struct BindingGeneratorGo;

// Replicate the config structure.

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    bindings: InnerConfig,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct InnerConfig {
    #[serde(default)]
    go: gen_go::Config,
}

impl uniffi_bindgen::BindingGenerator for BindingGeneratorGo {
    type Config = Config;

    fn new_config(&self, root_toml: &toml::Value) -> anyhow::Result<Self::Config> {
        Config::deserialize(root_toml.clone()).context("parse bindgen.go config")
    }

    fn update_component_configs(
        &self,
        settings: &uniffi_bindgen::GenerationSettings,
        components: &mut Vec<uniffi_bindgen::Component<Self::Config>>,
    ) -> anyhow::Result<()> {
        for component in components {
            // Must happen before `derive_ffi_funcs`, so excluded items get no FFI declarations.
            uniffi_bindgen::interface::apply_exclusions(
                &mut component.ci,
                component.config.bindings.go.exclude(),
            );
            component.config.bindings.go.update_from_ci(&component.ci);
            if let Some(name) = &settings.cdylib {
                component.config.bindings.go.update_from_cdylib_name(name);
            }
        }
        Ok(())
    }

    fn write_bindings(
        &self,
        settings: &GenerationSettings,
        components: &[Component<Self::Config>],
    ) -> anyhow::Result<()> {
        for Component { ci, config } in components {
            let config = &config.bindings.go;

            let bindings_path = full_bindings_path(config, &settings.out_dir);
            fs::create_dir_all(&bindings_path)?;
            let go_file = bindings_path.join(format!("{}.go", ci.namespace()));
            let (header, wrapper) = generate_go_bindings(&config, &ci)?;
            fs::write(&go_file, wrapper)?;

            let header_file = bindings_path.join(config.header_filename());
            fs::write(header_file, header)?;

            if settings.try_format_code {
                match Command::new("go").arg("fmt").arg(&go_file).output() {
                    Ok(out) => {
                        if !out.status.success() {
                            let msg = match String::from_utf8(out.stderr) {
                                Ok(v) => v,
                                Err(e) => format!("{}", e).to_owned(),
                            };
                            println!(
                                "Warning: Unable to auto-format {} using go fmt: {}",
                                go_file.file_name().unwrap(),
                                msg
                            )
                        }
                    }
                    Err(e) => {
                        println!(
                            "Warning: Unable to auto-format {} using go fmt: {}",
                            go_file.file_name().unwrap(),
                            e
                        )
                    }
                }
            }
        }
        Ok(())
    }
}

fn full_bindings_path(config: &gen_go::Config, out_dir: &Utf8Path) -> Utf8PathBuf {
    let package_path: Utf8PathBuf = config.package_name().split('.').collect();
    Utf8PathBuf::from(out_dir).join(package_path)
}

/// Load a UniFFI global config file passed via `--config`.
///
/// UniFFI ignores every top-level section it doesn't know: it warns about an old-style flat
/// config file and says nothing about a partly migrated one. Either way settings such as `go_mod`
/// or `package_name` would be silently dropped, so reject such files with a migration hint.
fn load_global_config(
    path: &Utf8Path,
    bindgen_paths: &mut BindgenPaths,
) -> anyhow::Result<GlobalConfig> {
    let contents = fs::read_to_string(path)?;
    ensure_global_config_format(&contents, path)?;

    let (global_config, crate_roots) = GlobalConfig::from_file(path)?;
    if let Some(layer) = crate_roots {
        bindgen_paths.add_layer(layer);
    }
    Ok(global_config)
}

/// The top-level sections read by `uniffi_bindgen::GlobalConfig::from_file`.
const GLOBAL_CONFIG_SECTIONS: [&str; 3] = ["defaults", "crates", "crate-roots"];

fn ensure_global_config_format(contents: &str, path: &Utf8Path) -> anyhow::Result<()> {
    let table: toml::value::Table =
        toml::from_str(contents).with_context(|| format!("parse toml: {path}"))?;
    let ignored: Vec<String> = table
        .keys()
        .filter(|key| !GLOBAL_CONFIG_SECTIONS.contains(&key.as_str()))
        .map(|key| format!("`[{key}]`"))
        .collect();
    if !ignored.is_empty() {
        anyhow::bail!(
            "{path} has top-level sections that --config doesn't read: {}. --config takes a \
            UniFFI global config file, which only has `[defaults]`, `[crates.<crate_name>]` and \
            `[crate-roots]` at the top level. Move old-style flat settings under `[defaults]` \
            (e.g. `[bindings.go]` becomes `[defaults.bindings.go]`), or under \
            `[crates.<crate_name>]` to take precedence over the crate's own uniffi.toml. \
            See docs/CONFIGURATION.md.",
            ignored.join(", ")
        );
    }
    Ok(())
}

/// Turn `Result<T, Box<E>>` into `Result<T, E>` for every function, constructor and method.
///
/// Rust lowers a boxed error exactly like the error inside it, but UniFFI's loader panics with
/// "unknown throw type" when the error type is still wrapped in a `Box`.
fn unbox_throws_types(metadata: &mut MetadataGroupMap) {
    fn unbox(ty: Type) -> Type {
        match ty {
            Type::Box { inner_type } => unbox(*inner_type),
            other => other,
        }
    }

    for group in metadata.values_mut() {
        group.items = std::mem::take(&mut group.items)
            .into_iter()
            .map(|mut item| {
                let throws = match &mut item {
                    Metadata::Func(meta) => &mut meta.throws,
                    Metadata::Constructor(meta) => &mut meta.throws,
                    Metadata::Method(meta) => &mut meta.throws,
                    Metadata::TraitMethod(meta) => &mut meta.throws,
                    _ => return item,
                };
                *throws = throws.take().map(unbox);
                item
            })
            .collect();
    }
}

pub fn main() -> anyhow::Result<()> {
    let Cli {
        out_dir,
        no_format,
        config,
        library_mode: _,
        crate_name,
        source,
    } = Cli::parse();

    let mut bindgen_paths = BindgenPaths::default();
    let global_config = match &config {
        Some(config_path) => load_global_config(config_path, &mut bindgen_paths)?,
        None => GlobalConfig::default(),
    };
    bindgen_paths.add_cargo_metadata_layer(false)?;

    let loader = BindgenLoader::new(bindgen_paths, global_config);
    let binding_gen = BindingGeneratorGo;

    let mut metadata = loader.load_metadata(&source)?;
    unbox_throws_types(&mut metadata);
    let cis = loader.load_cis(metadata)?;
    let cdylib = loader.library_name(&source).map(|name| name.to_string());
    let mut components = loader.load_components(cis, |_ci, root_toml| {
        uniffi_bindgen::BindingGenerator::new_config(&binding_gen, &root_toml)
    })?;

    let settings = GenerationSettings {
        out_dir: out_dir.unwrap_or_else(|| {
            source
                .parent()
                .expect("source should have a parent directory")
                .to_path_buf()
        }),
        try_format_code: !no_format,
        cdylib,
    };

    uniffi_bindgen::BindingGenerator::update_component_configs(
        &binding_gen,
        &settings,
        &mut components,
    )?;

    for component in &mut components {
        component.ci.derive_ffi_funcs()?;
    }

    if let Some(crate_name) = &crate_name {
        components.retain(|component| component.ci.crate_name() == crate_name);
    }

    uniffi_bindgen::BindingGenerator::write_bindings(&binding_gen, &settings, &components)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(contents: &str) -> anyhow::Result<()> {
        ensure_global_config_format(contents, Utf8Path::new("uniffi.toml"))
    }

    #[test]
    fn accepts_global_config_files() {
        check("").unwrap();
        check("[defaults.bindings.go]\ngo_mod = \"example.com/m\"\n").unwrap();
        check("[crates.my_crate.bindings.go]\npackage_name = \"pkg\"\n").unwrap();
        check("[crate-roots]\nmy_crate = \"../my_crate\"\n").unwrap();
    }

    #[test]
    fn rejects_old_style_flat_config_files() {
        let err = check("[bindings.go]\ngo_mod = \"example.com/m\"\n").unwrap_err();
        assert!(err.to_string().contains("[defaults.bindings.go]"));
    }

    #[test]
    fn rejects_partly_migrated_config_files() {
        let err = check(
            "[defaults.bindings.go]\ngo_mod = \"example.com/m\"\n\
            [bindings.go.custom_types.Url]\ntype_name = \"url.URL\"\n\
            [crate_roots]\nmy_crate = \"../my_crate\"\n",
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("doesn't read: `[bindings]`, `[crate_roots]`."));
    }

    #[test]
    fn unboxes_throws_types() {
        let error = Type::Enum {
            module_path: "errors".into(),
            name: "MyError".into(),
        };
        let boxed = |ty: &Type| Type::Box {
            inner_type: Box::new(ty.clone()),
        };
        let func = |name: &str, throws: Option<Type>| {
            Metadata::Func(uniffi_meta::FnMetadata {
                module_path: "errors".into(),
                name: name.into(),
                orig_name: None,
                is_async: false,
                inputs: vec![],
                // A boxed return type is fine and must be left alone.
                return_type: Some(boxed(&Type::String)),
                throws,
                checksum: None,
                docstring: None,
            })
        };
        let mut metadata = MetadataGroupMap::new();
        metadata.insert(
            "errors".into(),
            uniffi_meta::MetadataGroup {
                namespace: uniffi_meta::NamespaceMetadata {
                    crate_name: "errors".into(),
                    name: "errors".into(),
                },
                namespace_docstring: None,
                items: [
                    func("boxed", Some(boxed(&error))),
                    func("boxed_twice", Some(boxed(&boxed(&error)))),
                    func("plain", Some(error.clone())),
                    func("infallible", None),
                ]
                .into(),
            },
        );

        unbox_throws_types(&mut metadata);

        let expected = [
            func("boxed", Some(error.clone())),
            func("boxed_twice", Some(error.clone())),
            func("plain", Some(error)),
            func("infallible", None),
        ]
        .into();
        assert_eq!(metadata["errors"].items, expected);
        // The loader used to panic here.
        uniffi_bindgen::ComponentInterface::from_metadata(metadata.remove("errors").unwrap())
            .unwrap();
    }
}
