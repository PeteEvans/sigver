use problems::Problems;
use proc_macro::TokenStream;
use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::token::{Async, Comma};
use syn::{
    AngleBracketedGenericArguments, FnArg, GenericArgument, ItemFn, Pat, PatIdent, PatReference,
    PatType, PathArguments, PathSegment, ReturnType, TraitBound, Type, TypeParamBound, Visibility,
};

mod problems;

/// The attribute macro implementation. It does not change the code but instead asserts the
/// signature defined in the attribute is 'consistent' with the function it is attached to.
///
/// This is checking two rust function signatures against each other as required against actual
/// verification.
#[proc_macro_attribute]
pub fn assert(attr: TokenStream, function: TokenStream) -> TokenStream {
    // Get the syntax trees for the attribute (which should be a rust syntax function spec and the function)
    let required_ast: ItemFn = match syn::parse(attr) {
        Ok(required_ast) => required_ast,
        Err(error) => return error.to_compile_error().into(),
    };
    let actual_ast: ItemFn = match syn::parse(function.clone()) {
        Ok(actual_ast) => actual_ast,
        Err(error) => return error.to_compile_error().into(),
    };
    match check_signatures(&required_ast, &actual_ast) {
        Ok(()) => function,
        Err(problems) => problems
            .into_error(&actual_ast.sig)
            .to_compile_error()
            .into(),
    }
}

/// Check the parts of the signature we care about
fn check_signatures(required_ast: &ItemFn, actual_ast: &ItemFn) -> Result<(), Problems> {
    let mut problems = Problems::default();
    check_asyncness(&required_ast, &actual_ast, &mut problems);
    check_visibility(&required_ast, actual_ast, &mut problems);
    check_name(required_ast, actual_ast, &mut problems);
    check_parameters(required_ast, actual_ast, &mut problems);
    check_return_parameter(required_ast, actual_ast, &mut problems);
    if problems.has_any() {
        return Err(problems);
    }
    Ok(())
}

/// The async status of the signature must match
fn check_asyncness(required_ast: &ItemFn, actual_ast: &ItemFn, problems: &mut Problems) {
    let as_async_str = |item: &ItemFn| match item.sig.asyncness {
        Some(_) => "async",
        None => "<synchronous>",
    };
    if as_async_str(required_ast) != as_async_str(actual_ast) {
        problems.add(
            "Function's async",
            as_async_str(required_ast),
            as_async_str(actual_ast),
        );
    }
}

/// The visibility/scope of the signature must match
fn check_visibility(required_ast: &ItemFn, actual_ast: &ItemFn, problems: &mut Problems) {
    if required_ast.vis != actual_ast.vis {
        let required_as_string = to_visibility_string(&required_ast);
        let actual_as_string = to_visibility_string(&actual_ast);
        problems.add(
            "Function's Visibility",
            required_as_string,
            actual_as_string,
        );
    }
}

/// Helper for string visibilities.
fn to_visibility_string(required_ast: &&ItemFn) -> String {
    match &required_ast.vis {
        Visibility::Public(_) => "pub".to_string(),
        Visibility::Restricted(r) => format!("pub({})", r.path.clone().into_token_stream()),
        Visibility::Inherited => "<<inherited>>".to_string(),
    }
}

/// The name from the signature must match
fn check_name(required_ast: &ItemFn, actual_ast: &ItemFn, problems: &mut Problems) {
    if required_ast.sig.ident != actual_ast.sig.ident {
        problems.add(
            "Function's Name",
            &required_ast.sig.ident,
            &actual_ast.sig.ident,
        );
    }
}

/// The parameter list must match (within limited bounds)
fn check_parameters(required_ast: &ItemFn, actual_ast: &ItemFn, problems: &mut Problems) {
    let required = &required_ast.sig.inputs;
    let actual = &actual_ast.sig.inputs;

    // Self param
    let required_self_param = find_self_param(required);
    let actual_self_param = find_self_param(actual);
    if actual_self_param.is_some() != required_self_param.is_some() {
        problems.add(
            "Self Parameter",
            required_self_param.map_or_else(|| "Nothing", |_| "Self"),
            actual_self_param.map_or_else(|| "Nothing", |_| "Self"),
        );
    }

    // Non-Self parameters
    let required_params = find_non_self_param(required);
    let actual_params = find_non_self_param(actual);

    // Number of non-self params
    if required_params.len() != actual_params.len() {
        problems.add(
            "Non-Self Parameter List Length",
            &required_params.len(),
            &actual_params.len(),
        );
        return;
    }

    required_params
        .iter()
        .zip(actual_params.iter())
        .for_each(|(required, actual)| {
            check_parameter_name(required, actual, problems);
            check_parameter_type(required, actual, problems);
        })
}

/// The return parameter must match (within limited bounds)
fn check_return_parameter(required_ast: &ItemFn, actual_ast: &ItemFn, problems: &mut Problems) {
    let required = &required_ast.sig.output;
    let actual = &actual_ast.sig.output;
    // Self param
    let required_return = find_return_param(required);
    let actual_return = find_return_param(actual);
    match (required_return, actual_return) {
        (Some(r), Some(a)) => {
            // There can be multiple type names so we want the inner
            let required_type_names = find_types_in_type_pattern(r, problems)
                .iter()
                .map(|t| find_type_name(t, problems))
                .collect::<Vec<_>>();
            let actual_type_names = find_types_in_type_pattern(a, problems)
                .iter()
                .map(|t| find_type_name(t, problems))
                .collect::<Vec<_>>();
            for required_type_name in required_type_names {
                if !actual_type_names.contains(&required_type_name) {
                    problems.add(
                        "Return Parameter Type",
                        &required_type_name,
                        format!("{}", actual_type_names.join(", ").as_str()),
                    );
                }
            }
        }
        (None, None) => (),

        _ => {
            problems.add(
                "Return Parameter",
                required_return.map_or_else(|| "Nothing", |_| "Self"),
                actual_return.map_or_else(|| "Nothing", |_| "Self"),
            );
        }
    }
}

fn check_parameter_name(required: &PatType, actual: &PatType, problems: &mut Problems) {
    let required_name = find_name_in_pattern(required.pat.as_ref(), problems);
    let actual_name = find_name_in_pattern(actual.pat.as_ref(), problems);
    match (&required_name, &actual_name) {
        (Some(required_name), Some(actual_name)) => {
            if required_name != actual_name {
                problems.add("Parameter Name", &required_name, &actual_name);
            }
        }
        _ => problems.add_simple("Required or Actual Parameter Name was missing."),
    }
}

// Find the name in a pattern
fn find_name_in_pattern(pat: &Pat, problems: &mut Problems) -> Option<String> {
    match pat {
        Pat::Ident(PatIdent { ident, .. }) => Some(ident.to_string()),
        Pat::Reference(PatReference { pat: boxed_pat, .. }) => {
            // Hello evil types which want recursion....
            find_name_in_pattern(boxed_pat.as_ref(), problems)
        }
        _ => {
            problems.add_simple("Unable to interpret a parameter's name.");
            None
        }
    }
}

fn check_parameter_type(required: &PatType, actual: &PatType, problems: &mut Problems) {
    let required_types = find_types_in_type_pattern(required.ty.as_ref(), problems);
    let actual_types = find_types_in_type_pattern(actual.ty.as_ref(), problems);
    if required_types.is_empty() || actual_types.is_empty() {
        problems.add_simple("Unable to interpret a parameter's type.");
    } else {
        let required_type_names = required_types
            .iter()
            .map(|required_type| find_type_name(required_type, problems))
            .collect::<Vec<_>>();
        let actual_type_names = actual_types
            .iter()
            .map(|actual_type| find_type_name(actual_type, problems))
            .collect::<Vec<_>>();
        for required_type_name in required_type_names {
            if !actual_type_names.contains(&required_type_name) {
                problems.add(
                    "Parameter Type",
                    &required_type_name,
                    format!("{}", actual_type_names.join(", ").as_str()),
                );
            }
        }
    }
}

fn find_types_in_type_pattern<'t, 'p>(ty: &'t Type, problems: &'p mut Problems) -> Vec<&'t Type> {
    match ty {
        Type::Array(array) => find_types_in_type_pattern(&array.elem, problems),
        Type::FnPtr(_) => vec![ty],
        Type::Group(group) => find_types_in_type_pattern(&group.elem, problems),
        Type::ImplTrait(_) => {
            vec![ty]
        }
        Type::Infer(i) => {
            problems
                .add_simple(format!("Unexpected inferred type {:?}", i.underscore_token).as_ref());
            vec![]
        }
        Type::Macro(m) => {
            problems.add_simple(format!("Unexpected macro in type position {:?}", m.mac).as_ref());
            vec![]
        }
        Type::Never(_) => vec![ty],
        Type::Paren(p) => find_types_in_type_pattern(&p.elem, problems),
        // We seem to end up here
        Type::Path(p) => {
            // For generic types we want the inner types from the path
            match p.path.segments.last() {
                Some(PathSegment {
                    arguments:
                        PathArguments::AngleBracketed(AngleBracketedGenericArguments { args, .. }),
                    ..
                }) => {
                    let mut types = vec![ty];
                    let mut nested = args
                        .iter()
                        .filter_map({
                            |ty| {
                                if let GenericArgument::Type(ty) = ty {
                                    Some(ty)
                                } else {
                                    None
                                }
                            }
                        })
                        .flat_map(|t| find_types_in_type_pattern(t, problems))
                        .collect::<Vec<_>>();
                    types.append(&mut nested);
                    types
                }
                _ => {
                    // Last path segment is not a generic, so return the type
                    vec![ty]
                }
            }
        }
        Type::Ptr(p) => find_types_in_type_pattern(&p.elem, problems),
        Type::Reference(r) => find_types_in_type_pattern(&r.elem, problems),
        Type::Slice(slice) => find_types_in_type_pattern(&slice.elem, problems),
        Type::TraitObject(_to) => vec![ty],
        Type::Tuple(_) => vec![&ty],
        Type::Verbatim(v) => {
            problems.add_simple(format!("Something unexpected in type position {:?}", v).as_ref());
            vec![]
        }
        _ => {
            problems.add_simple("Unexpected type in pattern.");
            vec![]
        }
    }
}

fn find_type_name(ty: &Type, problems: &mut Problems) -> String {
    match ty {
        Type::Path(path) => match path.path.segments.last() {
            Some(last_segment) => last_segment.ident.to_string(),
            None => {
                problems.add_simple("Type resolved to an empty path.");
                "<<missing>>".to_string()
            }
        },
        Type::TraitObject(to) => {
            match to.bounds.iter().find_map(|bound| match bound {
                TypeParamBound::Trait(TraitBound { path, .. }) => Some(path),
                _ => None,
            }) {
                Some(path) => match path.segments.last() {
                    Some(last_segment) => last_segment.ident.to_string(),
                    None => {
                        problems.add_simple("Trait resolved to an empty path.");
                        "<<missing>>".to_string()
                    }
                },
                None => {
                    problems.add_simple(
                        format!("Unexpected trait object in type position {:?}", to).as_ref(),
                    );
                    "".to_string()
                }
            }
        }
        Type::ImplTrait(it) => {
            match it.bounds.iter().find_map(|bound| match bound {
                TypeParamBound::Trait(TraitBound { path, .. }) => Some(path),
                _ => None,
            }) {
                Some(path) => match path.segments.last() {
                    Some(last_segment) => last_segment.ident.to_string(),
                    None => {
                        problems.add_simple("Trait resolved to an empty path.");
                        "<<missing>>".to_string()
                    }
                },
                None => {
                    problems.add_simple(
                        format!("Unexpected impl trait in type position {:?}", it).as_ref(),
                    );
                    "".to_string()
                }
            }
        }
        _ => {
            problems.add_simple("Type did not resolve to a type path.");
            "<<missing>>".to_string()
        }
    }
}

/// Find the self param in the arguments list.
fn find_self_param(required: &Punctuated<FnArg, Comma>) -> Option<&FnArg> {
    required.iter().find(|&arg| match arg {
        FnArg::Receiver(_) => true,
        FnArg::Typed(_) => false,
    })
}

/// Find the return param in the arguments list.
fn find_return_param(required: &ReturnType) -> Option<&Type> {
    match required {
        ReturnType::Default => None,
        ReturnType::Type(_arg, rt) => Some(rt.as_ref()),
    }
}

/// Find the non-self parameters in the arguments list.
fn find_non_self_param(required: &Punctuated<FnArg, Comma>) -> Vec<&PatType> {
    required
        .iter()
        .filter_map(|arg| match arg {
            FnArg::Receiver(_) => None,
            FnArg::Typed(typed_arg) => Some(typed_arg),
        })
        .collect()
}
