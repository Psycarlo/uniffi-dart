use genco::prelude::*;
use uniffi_bindgen::interface::{Argument, AsType, DefaultValue, Type};
use uniffi_bindgen::ComponentInterface;

use super::enums::has_variant_classes;
use super::oracle::DartCodeOracle;
use super::primitives::render_interface_default_value;

fn enum_name_from_type(ty: &Type) -> Option<&str> {
    match ty {
        Type::Enum { name, .. } => Some(name),
        Type::Optional { inner_type } => enum_name_from_type(inner_type),
        _ => None,
    }
}

/// The Dart constant for a default value, or `None` when there is none, which
/// makes the parameter required. An enum whose variants are classes has no
/// constant to name: a flat error's variant needs its message, which only Rust
/// supplies.
pub(crate) fn render_default_value(
    default_value: &DefaultValue,
    ty: &Type,
    ci: &ComponentInterface,
) -> Option<String> {
    render_interface_default_value(default_value, ty, |ty, variant| {
        let enum_name = enum_name_from_type(ty)?;
        if ci.get_enum_definition(enum_name).is_some_and(|e| has_variant_classes(ci, e)) {
            return None;
        }
        let variant_name = DartCodeOracle::enum_variant_name(variant);
        Some(format!("{}.{variant_name}", DartCodeOracle::class_name(enum_name)))
    })
}

pub(crate) fn render_argument_param(
    arg: &Argument,
    type_tokens: dart::Tokens,
    ci: &ComponentInterface,
) -> dart::Tokens {
    let name = DartCodeOracle::var_name(arg.name());

    if let Some(default_value) = arg.default_value() {
        if let Some(default_expr) = render_default_value(default_value, &arg.as_type(), ci) {
            quote!($type_tokens $name = $(default_expr))
        } else {
            quote!(required $type_tokens $name)
        }
    } else {
        quote!(required $type_tokens $name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_default_that_names_a_variant_class_is_left_out() {
        let ci = ComponentInterface::from_webidl(
            r#"
                namespace fixture {
                    void take(optional Plain p = "A", optional Flat f = "A", optional Flat? g = null);
                };
                enum Plain { "A" };
                [Error] enum Flat { "A" };
            "#,
            "fixture",
        )
        .unwrap();
        let take = ci.get_function_definition("take").unwrap();
        let default = |i: usize| {
            let arg = &take.arguments()[i];
            render_default_value(arg.default_value().unwrap(), &arg.as_type(), &ci)
        };
        assert_eq!(default(0).as_deref(), Some("Plain.a"));
        assert_eq!(default(1), None);
        assert_eq!(default(2).as_deref(), Some("null"));
    }
}
