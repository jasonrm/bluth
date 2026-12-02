use std::collections::{HashMap, HashSet};

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::parse::ParseStream;
use syn::spanned::Spanned;
use syn::{
    Attribute, Data, DeriveInput, Fields, GenericArgument, Ident, LitStr, Meta, PathArguments,
    Token, Type,
};

struct RouteSpec {
    method: Option<Ident>,
    pattern: String,
    pattern_span: Span,
}

enum Segment {
    Literal(String),
    Param(String),
}

struct RouteField {
    ident: Ident,
    ty: Type,
    query_name: Option<String>,
    is_option: bool,
    span: Span,
}

fn err(span: Span, msg: impl std::fmt::Display) -> syn::Error {
    syn::Error::new(span, msg)
}

pub fn derive_route_impl(input: &DeriveInput, bluth: &TokenStream) -> syn::Result<TokenStream> {
    let spec = parse_route_attr(&input.attrs)?;
    let segments = parse_pattern(&spec.pattern, spec.pattern_span)?;
    let placeholder_names: HashSet<&str> = segments
        .iter()
        .filter_map(|s| match s {
            Segment::Param(name) => Some(name.as_str()),
            Segment::Literal(_) => None,
        })
        .collect();

    let Data::Struct(data) = &input.data else {
        return Err(err(
            input.ident.span(),
            "Route can only be derived for unit structs or structs with named fields",
        ));
    };

    let fields = match &data.fields {
        Fields::Unit => Vec::new(),
        Fields::Named(named) => named
            .named
            .iter()
            .map(|f| {
                let ident = f
                    .ident
                    .clone()
                    .ok_or_else(|| err(f.span(), "expected named field"))?;
                let query_name = parse_query_attr(&f.attrs, &ident)?;
                let is_option = unwrap_option(&f.ty).is_some();
                Ok(RouteField {
                    ident,
                    ty: f.ty.clone(),
                    query_name,
                    is_option,
                    span: f.span(),
                })
            })
            .collect::<syn::Result<Vec<_>>>()?,
        Fields::Unnamed(_) => {
            return Err(err(
                input.ident.span(),
                "Route can only be derived for unit structs or structs with named fields",
            ));
        }
    };

    let mut path_fields: HashMap<String, &RouteField> = HashMap::new();
    let mut query_fields: Vec<&RouteField> = Vec::new();
    for field in &fields {
        if field.query_name.is_some() {
            query_fields.push(field);
        } else {
            let name = field.ident.to_string();
            if !placeholder_names.contains(name.as_str()) {
                return Err(err(
                    field.span,
                    format!(
                        "field `{name}` does not match any `{{{name}}}` placeholder in route `{}`; annotate with `#[query]` for a query parameter",
                        spec.pattern
                    ),
                ));
            }
            path_fields.insert(name, field);
        }
    }

    for &placeholder in &placeholder_names {
        if !path_fields.contains_key(placeholder) {
            return Err(err(
                spec.pattern_span,
                format!("route placeholder `{{{placeholder}}}` has no matching struct field"),
            ));
        }
    }

    let name = &input.ident;
    let vis = &input.vis;
    let pattern = &spec.pattern;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let display_segments = segments.iter().map(|seg| match seg {
        Segment::Literal(lit) => quote!(f.write_str(#lit)?;),
        Segment::Param(param) => {
            let ident = &path_fields[param].ident;
            quote!(#bluth::route::write_encoded_segment(&self.#ident, f)?;)
        }
    });

    let display_queries = if query_fields.is_empty() {
        quote!()
    } else {
        let writes = query_fields.iter().map(|field| {
            let ident = &field.ident;
            let qname = field.query_name.as_deref().unwrap();
            if field.is_option {
                quote!(#bluth::route::write_optional_query_value(#qname, &self.#ident, &mut __bluth_q)?;)
            } else {
                quote!(#bluth::route::write_query_value(#qname, &self.#ident, &mut __bluth_q)?;)
            }
        });
        quote! {
            let mut __bluth_q = #bluth::route::QueryString::new(f);
            #(#writes)*
        }
    };

    let from_parts_body = if fields.is_empty() {
        quote!(::core::result::Result::Ok(Self))
    } else {
        let field_parses = fields.iter().map(|field| {
            let ident = &field.ident;
            if let Some(qname) = &field.query_name {
                if field.is_option {
                    quote!(#ident: #bluth::route::parse_optional_query_param(__bluth_query, #qname)?)
                } else {
                    quote!(#ident: #bluth::route::parse_query_param(__bluth_query, #qname)?)
                }
            } else {
                let pname = ident.to_string();
                quote!(#ident: #bluth::route::parse_path_param(__bluth_path, #pname)?)
            }
        });
        quote! {
            ::core::result::Result::Ok(Self {
                #(#field_parses),*
            })
        }
    };

    let method_impl = if let Some(method) = &spec.method {
        quote! {
            impl #impl_generics #bluth::MethodRoute for #name #ty_generics #where_clause {
                const METHOD: #bluth::HttpMethod = #bluth::HttpMethod::#method;
            }
        }
    } else {
        quote!()
    };

    let new_impl = if fields.is_empty() {
        quote!()
    } else {
        let args = fields.iter().map(|f| {
            let ident = &f.ident;
            let ty = &f.ty;
            quote!(#ident: #ty)
        });
        let inits = fields.iter().map(|f| &f.ident);
        quote! {
            impl #impl_generics #name #ty_generics #where_clause {
                #[allow(dead_code)]
                #vis const fn new(#(#args),*) -> Self {
                    Self { #(#inits),* }
                }
            }
        }
    };

    Ok(quote! {
        #new_impl

        impl #impl_generics #bluth::Route for #name #ty_generics #where_clause {
            const PATTERN: &'static str = #pattern;
        }

        #method_impl

        impl #impl_generics ::core::fmt::Display for #name #ty_generics #where_clause {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #(#display_segments)*
                #display_queries
                ::core::result::Result::Ok(())
            }
        }

        impl #impl_generics #bluth::attr::AttrValue for #name #ty_generics #where_clause {
            fn write_attr(&self, name: &dyn ::core::fmt::Display, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::write!(f, " {name}=\"{}\"", #bluth::html::EscapedAttr(self))
            }
        }

        impl #impl_generics #bluth::FromRouteParts for #name #ty_generics #where_clause {
            fn from_route_parts(
                __bluth_path: &[(&str, &str)],
                __bluth_query: &str,
            ) -> ::core::result::Result<Self, #bluth::Error> {
                let _ = (__bluth_path, __bluth_query);
                #from_parts_body
            }
        }
    })
}

fn parse_route_attr(attrs: &[Attribute]) -> syn::Result<RouteSpec> {
    let mut found: Option<RouteSpec> = None;
    for attr in attrs.iter().filter(|a| a.path().is_ident("route")) {
        if found.is_some() {
            return Err(err(attr.span(), "duplicate #[route(...)] attribute"));
        }
        let spec = attr.parse_args_with(parse_route_args)?;
        found = Some(spec);
    }
    found.ok_or_else(|| {
        err(
            Span::call_site(),
            "#[derive(Route)] requires #[route(\"/...\")] or #[route(GET \"/...\")]",
        )
    })
}

fn parse_route_args(input: ParseStream<'_>) -> syn::Result<RouteSpec> {
    let method = if input.peek(Ident) {
        let ident: Ident = input.parse()?;
        let variant = match ident.to_string().as_str() {
            "GET" => "Get",
            "POST" => "Post",
            "PUT" => "Put",
            "PATCH" => "Patch",
            "DELETE" => "Delete",
            other => {
                return Err(err(
                    ident.span(),
                    format!(
                        "invalid HTTP method `{other}`; expected GET, POST, PUT, PATCH, or DELETE"
                    ),
                ));
            }
        };
        Some(Ident::new(variant, ident.span()))
    } else {
        None
    };

    let lit: LitStr = input.parse()?;
    if !input.is_empty() {
        return Err(err(input.span(), "unexpected tokens in #[route(...)]"));
    }
    let pattern = lit.value();
    if !pattern.starts_with('/') {
        return Err(err(lit.span(), "route pattern must start with `/`"));
    }
    Ok(RouteSpec {
        method,
        pattern,
        pattern_span: lit.span(),
    })
}

fn parse_pattern(pattern: &str, span: Span) -> syn::Result<Vec<Segment>> {
    let mut segments = Vec::new();
    let mut seen = HashSet::new();
    let mut rest = pattern;

    while !rest.is_empty() {
        if let Some(open) = rest.find('{') {
            if rest[..open].contains('}') {
                return Err(err(span, "unexpected `}` in route pattern"));
            }
            if open > 0 {
                segments.push(Segment::Literal(rest[..open].to_owned()));
            }
            let after_open = &rest[open + 1..];
            let Some(close) = after_open.find('}') else {
                return Err(err(span, "unclosed `{` in route pattern"));
            };
            let name = &after_open[..close];
            if name.is_empty() || name.contains('{') || name.contains('/') {
                return Err(err(span, format!("invalid placeholder `{{{name}}}` in route pattern")));
            }
            if !seen.insert(name.to_owned()) {
                return Err(err(
                    span,
                    format!("duplicate placeholder `{{{name}}}` in route pattern"),
                ));
            }
            segments.push(Segment::Param(name.to_owned()));
            rest = &after_open[close + 1..];
        } else {
            if rest.contains('}') {
                return Err(err(span, "unexpected `}` in route pattern"));
            }
            segments.push(Segment::Literal(rest.to_owned()));
            break;
        }
    }

    Ok(segments)
}

fn parse_query_attr(attrs: &[Attribute], field_ident: &Ident) -> syn::Result<Option<String>> {
    let mut query_name: Option<String> = None;
    for attr in attrs.iter().filter(|a| a.path().is_ident("query")) {
        if query_name.is_some() {
            return Err(err(attr.span(), "duplicate #[query] attribute on field"));
        }
        let parsed = match &attr.meta {
            Meta::Path(_) => field_ident.to_string(),
            Meta::List(_) => attr.parse_args_with(|input: ParseStream<'_>| {
                let key: Ident = input.parse()?;
                if key != "name" {
                    return Err(err(key.span(), "expected `name = \"...\"`"));
                }
                input.parse::<Token![=]>()?;
                let lit: LitStr = input.parse()?;
                if !input.is_empty() {
                    return Err(err(input.span(), "unexpected tokens in #[query(...)]"));
                }
                Ok(lit.value())
            })?,
            Meta::NameValue(_) => {
                return Err(err(
                    attr.span(),
                    "expected `#[query]` or `#[query(name = \"...\")]`",
                ));
            }
        };
        query_name = Some(parsed);
    }
    Ok(query_name)
}

fn unwrap_option(ty: &Type) -> Option<&Type> {
    let Type::Path(tp) = ty else { return None };
    let seg = tp
        .qself
        .is_none()
        .then(|| tp.path.segments.last())
        .flatten()?;
    let PathArguments::AngleBracketed(ab) = &seg.arguments else {
        return None;
    };
    (seg.ident == "Option" && ab.args.len() == 1).then(|| match ab.args.first()? {
        GenericArgument::Type(inner) => Some(inner),
        _ => None,
    })?
}
