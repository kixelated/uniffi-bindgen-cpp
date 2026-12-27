mod callback_interface;
mod compounds;
mod custom;
mod enum_;
pub(crate) mod filters;
mod miscellany;
mod object;
mod primitives;
mod record;

use std::{
    borrow::Borrow,
    cell::{Cell, RefCell},
    collections::{BTreeSet, HashMap},
    format,
};

use anyhow::{Context, Result};
use askama::Template;
use filters::CppCodeOracle;
use serde::{Deserialize, Serialize};
use topological_sort::{DependencyLink, TopologicalSort};
use uniffi_bindgen::{interface::*, ComponentInterface};

use crate::bindings::cpp::gen_cpp::filters::callback_interface_name;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum EnumStyle {
    Capitalized,
    Google,
}

impl Default for EnumStyle {
    fn default() -> Self {
        EnumStyle::Google
    }
}

#[derive(Clone, Deserialize, Serialize, Debug, Default)]
struct CustomTypesConfig {
    imports: Option<Vec<String>>,
    type_name: Option<String>,
    into_custom: String,
    from_custom: String,
}

impl CustomTypesConfig {
    fn lift(&self, name: &str) -> String {
        self.into_custom.replace("{}", name)
    }
    fn lower(&self, name: &str) -> String {
        self.from_custom.replace("{}", name)
    }
}

/// How generated functions report a Rust error.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorStyle {
    /// Throw the error as a C++ exception.
    #[default]
    Exceptions,
    /// Return `uniffi::expected<T, E>` and never throw, so the bindings build with
    /// exceptions disabled.
    Expected,
}

thread_local! {
    // The type oracle renders type labels without access to the config, and the error style
    // changes how an error type is spelled, so generation publishes it here.
    static ERROR_STYLE: Cell<ErrorStyle> = const { Cell::new(ErrorStyle::Exceptions) };

    // uniffi's `rename` misses some types, such as a constructor's error, so the oracle renames
    // each type it renders as well.
    static RENAMES: RefCell<HashMap<String, String>> = RefCell::default();
}

pub(crate) fn error_style() -> ErrorStyle {
    ERROR_STYLE.with(Cell::get)
}

/// `ty` with every type it names under its new name.
pub(crate) fn renamed(mut ty: Type) -> Type {
    RENAMES.with(|renames| {
        let renames = renames.borrow();
        if !renames.is_empty() {
            ty.rename_recursive(&|name| renames.get(name).map_or(name, String::as_str).into());
        }
    });
    ty
}

#[derive(Clone, Deserialize, Serialize, Debug, Default)]
pub(crate) struct Config {
    #[serde(default)]
    custom_types: HashMap<String, CustomTypesConfig>,
    #[serde(default)]
    enum_style: EnumStyle,
    #[serde(default)]
    error_style: ErrorStyle,
    #[serde(default)]
    strip_type_prefix: Option<String>,
    #[serde(default)]
    strip_function_prefix: Option<String>,
    /// Every type renamed by `strip_type_prefix`, across all components, old name to new.
    #[serde(skip)]
    pub(crate) renames: HashMap<String, String>,
}

impl Config {
    pub(crate) fn expected(&self) -> bool {
        self.error_style == ErrorStyle::Expected
    }

    /// This configuration with errors returned rather than thrown.
    pub(crate) fn with_expected(&self) -> Self {
        Self {
            error_style: ErrorStyle::Expected,
            ..self.clone()
        }
    }

    pub(crate) fn enum_style(&self) -> &EnumStyle {
        &self.enum_style
    }

    pub(crate) fn strip_type_prefix(&self) -> Option<&str> {
        self.strip_type_prefix.as_deref()
    }

    pub(crate) fn strip_function_prefix(&self) -> Option<&str> {
        self.strip_function_prefix.as_deref()
    }
}

#[derive(Clone, Deserialize, Serialize, Debug, Default)]
pub(crate) struct ScaffoldingConfig {
    #[serde(default)]
    namespace: Option<String>,
    #[serde(default)]
    enum_style: EnumStyle,
}

#[derive(Template)]
#[template(syntax = "cpp", escape = "none", path = "cpp_scaffolding.cpp")]
struct CppScaffolding<'a> {
    ci: &'a ComponentInterface,
    config: &'a ScaffoldingConfig,
}

impl<'a> CppScaffolding<'a> {
    fn new(ci: &'a ComponentInterface, config: &'a ScaffoldingConfig) -> Self {
        Self { ci, config }
    }
}

#[derive(Template)]
#[template(syntax = "cpp", escape = "none", path = "internal_types.cpp")]
struct InternalTypeRenderer<'a> {
    ci: &'a ComponentInterface,
    config: &'a Config,
}

#[derive(Template)]
#[template(syntax = "cpp", escape = "none", path = "types.cpp")]
struct TypeRenderer<'a> {
    ci: &'a ComponentInterface,
    config: &'a Config,
}

#[derive(Template)]
#[template(syntax = "cpp", escape = "none", path = "scaffolding.hpp")]
struct ScaffoldingHeader<'a> {
    ci: &'a ComponentInterface,
}

impl<'a> ScaffoldingHeader<'a> {
    fn new(ci: &'a ComponentInterface) -> Self {
        Self { ci }
    }

    pub fn scaffolding_definitions(&self) -> impl Iterator<Item = FfiDefinition> + '_ {
        self.ci
            .callback_interface_definitions()
            .into_iter()
            .map(|cb| cb.vtable_definition())
            .chain(
                self.ci
                    .object_definitions()
                    .iter()
                    .flat_map(|o| o.vtable_definition()),
            )
            .map(Into::into)
            .chain(self.ci.iter_ffi_function_definitions().map(Into::into))
    }

    pub fn foreign_future_struct_definitions(&self) -> impl Iterator<Item = FfiStruct> + '_ {
        self.ci
            .ffi_definitions()
            .filter_map(|definition| match definition {
                FfiDefinition::Struct(ffi_struct)
                    if ffi_struct.name().starts_with("ForeignFuture") =>
                {
                    Some(ffi_struct)
                }
                _ => None,
            })
    }
}

#[derive(Template)]
#[template(syntax = "cpp", escape = "none", path = "wrapper.hpp")]
struct CppWrapperHeader<'a> {
    ci: &'a ComponentInterface,
    config: &'a Config,
    includes: RefCell<BTreeSet<String>>,
}

impl<'a> CppWrapperHeader<'a> {
    fn new(ci: &'a ComponentInterface, config: &'a Config) -> Self {
        let includes = config.custom_types.values().fold(
            BTreeSet::new(),
            |mut acc: BTreeSet<String>, custom_type| {
                if let Some(imports) = &custom_type.imports {
                    acc.extend(imports.iter().cloned());
                }
                acc
            },
        );

        Self {
            ci,
            config,
            includes: includes.into(),
        }
    }

    // XXX: This is somewhat evil, but necessary.
    //      Context: C++.
    //
    //      Certain types (e.g. records or objects) may depend on other types
    //      defined within the same interface definition, yet they have to be
    //      defined so in a specific order. This here method sorts types in
    //      different ways as required by different types.
    pub(crate) fn sorted_types(
        &self,
        types: impl Iterator<Item = &'a Type>,
    ) -> impl Iterator<Item = Type> {
        let mut definition_topology = self
            .ci
            .iter_local_types()
            .filter_map(|type_| {
                // We take into account only the Record and Enum types, as they are the
                // only types that can have member variables that reference other structures
                match type_ {
                    Type::Record { name, .. } => self
                        .ci
                        .get_record_definition(name.as_str())
                        .map(|record| (name, record.iter_types())),
                    Type::Enum { name, .. } => self
                        .ci
                        .get_enum_definition(name.as_str())
                        .map(|enum_| (name, enum_.iter_types())),
                    _ => None,
                }
            })
            .flat_map(|(name, types)| {
                types
                    .filter_map(type_name)
                    .map(|field_name| DependencyLink {
                        prec: field_name,
                        succ: name,
                    })
            })
            .collect::<TopologicalSort<_>>();

        let mut sorted: Vec<Type> = Vec::new();
        let mut emitted_names = BTreeSet::new();
        while !definition_topology.peek_all().is_empty() {
            let mut list = definition_topology.pop_all();
            list.sort();
            for name in list {
                // TopologicalSort preserves duplicate dependency links.  A record or
                // rich enum can mention the same named type more than once, causing
                // that type to be returned once per link.  Definitions, however,
                // must be emitted exactly once.
                if !emitted_names.insert(name) {
                    continue;
                }
                // Not `ci.get_type`: uniffi's `rename` leaves that index under the old names.
                let found = self
                    .ci
                    .iter_local_types()
                    .chain(self.ci.iter_external_types())
                    .find(|t| type_name(t) == Some(name));
                match found {
                    // External types are defined in their own namespace's header with their own
                    // converters declared, which we `#include`. They must not enter the local
                    // definition ordering, or we'd try to emit a definition we don't have.
                    Some(type_) if self.ci.is_external(&type_) => {}
                    Some(type_) => sorted.push(type_.clone()),
                    None => {
                        panic!("Type {} not found", name)
                    }
                }
            }
        }

        if !definition_topology.is_empty() {
            panic!("Cyclic dependency detected");
        }

        let rest = types
            .filter(|t| type_name(t).map_or(true, |name| !emitted_names.contains(name)))
            .cloned()
            .collect::<BTreeSet<_>>();

        sorted.into_iter().chain(rest)
    }

    pub(crate) fn external_namespaces(&self) -> Vec<String> {
        self.ci
            .iter_external_types()
            .filter_map(|ty| self.ci.namespace_for_type(ty).ok())
            .filter(|namespace| *namespace != self.ci.namespace())
            .map(str::to_string)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    pub(crate) fn external_ffi_converters(&self) -> Vec<String> {
        self.ci
            .iter_external_types()
            .filter_map(|ty| {
                let namespace = self.ci.namespace_for_type(ty).ok()?;
                if namespace == self.ci.namespace() {
                    return None;
                }
                Some(format!(
                    "{}::uniffi::{}",
                    namespace,
                    CppCodeOracle.find(ty).ffi_converter_name()
                ))
            })
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    pub(crate) fn includes(&self) -> Vec<String> {
        self.includes.borrow().iter().cloned().collect()
    }
}

fn type_name(ty: &Type) -> Option<&str> {
    match ty {
        Type::Record { name, .. }
        | Type::Object { name, .. }
        | Type::Enum { name, .. }
        | Type::Custom { name, .. } => Some(name),
        _ => None,
    }
}

#[allow(dead_code)]
#[derive(Template)]
#[template(syntax = "cpp", escape = "none", path = "wrapper.cpp")]
struct CppWrapper<'a> {
    ci: &'a ComponentInterface,
    config: &'a Config,
    internal_type_helper_code: String,
    type_helper_code: String,
}

impl<'a> CppWrapper<'a> {
    pub(crate) fn new(ci: &'a ComponentInterface, config: &'a Config) -> Self {
        Self {
            ci,
            config,
            internal_type_helper_code: InternalTypeRenderer { ci, config }.render().unwrap(),
            type_helper_code: TypeRenderer { ci, config }.render().unwrap(),
        }
    }

    pub(crate) fn initialization_fns(&self) -> Vec<String> {
        // Local callback/trait interfaces register their own vtable init.
        let local_types = self
            .ci
            .iter_local_types()
            .map(|t| CppCodeOracle.find(t))
            .filter_map(|ct| ct.initialization_fn());

        // External foreign-implementable callback/trait interfaces' vtable is registered in
        // the defining namespace, but the consuming namespace must still call its `init()` so Rust
        // can call back into a foreign implementation passed across
        let external_types = self
            .ci
            .iter_external_types()
            .filter(|t| match t {
                Type::Object { imp, .. } => imp.has_callback_interface(),
                Type::CallbackInterface { .. } => true,
                _ => false,
            })
            .filter_map(|t| {
                let namespace = self.ci.namespace_for_type(t).ok()?;
                let canonical = CppCodeOracle.find(t).canonical_name();
                Some(format!(
                    "{}::uniffi::{}::init",
                    namespace,
                    callback_interface_name(&canonical).ok()?
                ))
            });

        local_types.chain(external_types).collect()
    }
}

pub(crate) struct Bindings {
    pub(crate) scaffolding_header: String,
    pub(crate) header: String,
    pub(crate) source: String,
}

pub(crate) fn generate_cpp_bindings(ci: &ComponentInterface, config: &Config) -> Result<Bindings> {
    if config.expected() {
        // Foreign implementations report failure by throwing, and the foreign-future bridge
        // carries `std::exception_ptr`; neither has an expected-style design yet.
        if let Some(name) = ci
            .callback_interface_definitions()
            .iter()
            .map(|cbi| cbi.name())
            .chain(
                ci.object_definitions()
                    .iter()
                    .filter(|obj| obj.has_callback_interface())
                    .map(|obj| obj.name()),
            )
            .next()
        {
            anyhow::bail!(
                "error_style = \"expected\" does not support callback interfaces yet, but `{name}` is one"
            );
        }
    }
    ERROR_STYLE.with(|style| style.set(config.error_style));
    RENAMES.with(|renames| renames.replace(config.renames.clone()));

    let scaffolding_header = ScaffoldingHeader::new(ci)
        .render()
        .context("generating scaffolding header failed")?;
    let header = CppWrapperHeader::new(ci, config)
        .render()
        .context("generating C++ bindings header failed")?;
    let source = CppWrapper::new(ci, config)
        .render()
        .context("generating C++ bindings failed")?;

    Ok(Bindings {
        scaffolding_header,
        header,
        source,
    })
}

#[allow(unused)]
pub(crate) struct Scaffolding {
    pub(crate) cpp_scaffolding_source: String,
}

#[allow(unused)]
pub(crate) fn generate_cpp_scaffolding(
    ci: &ComponentInterface,
    config: &ScaffoldingConfig,
) -> Result<Scaffolding> {
    let cpp_scaffolding_source = CppScaffolding::new(ci, config)
        .render()
        .context("generating C++ scaffolding source failed")?;

    Ok(Scaffolding {
        cpp_scaffolding_source,
    })
}
