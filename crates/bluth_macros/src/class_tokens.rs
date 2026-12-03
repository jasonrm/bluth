use std::collections::{HashMap, HashSet};

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::parse::{ParseStream, discouraged::Speculative};
use syn::spanned::Spanned;
use syn::{
    Attribute, Data, DeriveInput, Expr, Fields, GenericArgument, GenericParam, Ident, LitBool,
    Meta, Pat, PathArguments, Token, Type, WherePredicate, parse_quote,
};

fn err(span: Span, msg: impl std::fmt::Display) -> syn::Error {
    syn::Error::new(span, msg)
}

#[derive(Clone)]
pub struct WhenRule {
    pub patterns: Vec<(Ident, Pat)>,
    pub expr: Expr,
    pub span: Span,
}

pub struct BoolClassAttr {
    pub when_true: Option<Expr>,
    pub when_false: Option<Expr>,
    pub span: Span,
}

struct ItemClassAttr {
    tokens: Vec<Expr>,
    when_rules: Vec<WhenRule>,
    no_new: Option<Span>,
}

enum FieldDefaultSpec {
    DefaultTrait,
    Expr(Expr),
}

pub fn parse_when_rule(input: ParseStream<'_>) -> syn::Result<WhenRule> {
    let kw = Ident::parse_any(input)?;
    let span = kw.span();
    if kw != "when" {
        return Err(err(span, "expected `when(field: pattern, ...) => expr`"));
    }
    let content;
    syn::parenthesized!(content in input);
    let mut patterns = Vec::new();
    while !content.is_empty() {
        let field: Ident = content.parse()?;
        content.parse::<Token![:]>()?;
        let pat = Pat::parse_multi_with_leading_vert(&content)?;
        patterns.push((field, pat));
        if content.peek(Token![,]) {
            content.parse::<Token![,]>()?;
        } else if !content.is_empty() {
            return Err(err(content.span(), "expected `,` between patterns in `when(...)`"));
        }
    }
    if patterns.is_empty() {
        return Err(err(
            span,
            "`when(...)` requires at least one field pattern, e.g. `when(intent: Intent::Primary)`",
        ));
    }
    input.parse::<Token![=>]>()?;
    let expr: Expr = input.parse()?;
    Ok(WhenRule {
        patterns,
        expr,
        span,
    })
}

pub fn peek_when_rule(input: ParseStream<'_>) -> bool {
    let fork = input.fork();
    matches!(Ident::parse_any(&fork), Ok(id) if id == "when") && fork.peek(syn::token::Paren)
}

pub fn emit_when_rule(path: &TokenStream, rule: &WhenRule, bluth: &TokenStream) -> TokenStream {
    let pats = rule.patterns.iter().map(|(field, pat)| quote!(#field: #pat));
    let expr = &rule.expr;
    quote! {
        if ::core::matches!(self, #path { #(#pats,)* .. }) {
            let __bluth_c = #expr;
            #bluth::attr::ClassTokens::write_class_tokens(&__bluth_c, __bluth_list)?;
        }
    }
}

pub fn parse_bool_class_attrs(attrs: &[Attribute]) -> syn::Result<Option<BoolClassAttr>> {
    let mut when_true: Option<Expr> = None;
    let mut when_false: Option<Expr> = None;
    let mut first_span: Option<Span> = None;

    for attr in attrs.iter().filter(|a| a.path().is_ident("class")) {
        first_span.get_or_insert_with(|| attr.span());
        if !matches!(attr.meta, Meta::List(_)) {
            return Err(err(
                attr.span(),
                "expected #[class(true = \"...\", false = \"...\")] on bool field",
            ));
        }
        attr.parse_args_with(|input: ParseStream<'_>| {
            if input.is_empty() {
                return Err(err(
                    input.span(),
                    "#[class(...)] on a field requires `true = ...` and/or `false = ...`",
                ));
            }
            while !input.is_empty() {
                let lit: LitBool = input.parse().map_err(|_| {
                    err(
                        input.span(),
                        "expected `true = ...` or `false = ...` inside #[class(...)] on a field",
                    )
                })?;
                input.parse::<Token![=]>()?;
                let expr: Expr = input.parse()?;
                if lit.value {
                    if when_true.is_some() {
                        return Err(err(lit.span(), "duplicate `true = ...` in #[class(...)]"));
                    }
                    when_true = Some(expr);
                } else {
                    if when_false.is_some() {
                        return Err(err(lit.span(), "duplicate `false = ...` in #[class(...)]"));
                    }
                    when_false = Some(expr);
                }
                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                } else if !input.is_empty() {
                    return Err(err(input.span(), "expected `,` in #[class(...)]"));
                }
            }
            Ok(())
        })?;
    }

    Ok(first_span.map(|span| BoolClassAttr {
        when_true,
        when_false,
        span,
    }))
}

pub fn emit_bool_class(bind: &TokenStream, attr: &BoolClassAttr, bluth: &TokenStream) -> TokenStream {
    let true_branch = match &attr.when_true {
        Some(expr) => quote! {
            let __bluth_c = #expr;
            #bluth::attr::ClassTokens::write_class_tokens(&__bluth_c, __bluth_list)?;
        },
        None => quote!(),
    };
    let false_branch = match &attr.when_false {
        Some(expr) => quote! {
            let __bluth_c = #expr;
            #bluth::attr::ClassTokens::write_class_tokens(&__bluth_c, __bluth_list)?;
        },
        None => quote!(),
    };
    quote! {
        let __bluth_b: bool = *#bind;
        if __bluth_b {
            #true_branch
        } else {
            #false_branch
        }
    }
}

fn parse_item_class_attrs(attrs: &[Attribute]) -> syn::Result<ItemClassAttr> {
    let mut tokens = Vec::new();
    let mut when_rules = Vec::new();
    let mut no_new: Option<Span> = None;

    for attr in attrs.iter().filter(|a| a.path().is_ident("class")) {
        if !matches!(attr.meta, Meta::List(_)) {
            return Err(err(
                attr.span(),
                "expected #[class(\"...\")] or #[class(when(...) => \"...\")]",
            ));
        }
        attr.parse_args_with(|input: ParseStream<'_>| {
            if input.is_empty() {
                return Err(err(input.span(), "#[class(...)] cannot be empty"));
            }
            while !input.is_empty() {
                if peek_when_rule(input) {
                    when_rules.push(parse_when_rule(input)?);
                } else {
                    let fork = input.fork();
                    if let Ok(id) = Ident::parse_any(&fork)
                        && id == "no_new"
                        && (fork.is_empty() || fork.peek(Token![,]))
                    {
                        input.advance_to(&fork);
                        if no_new.is_some() {
                            return Err(err(id.span(), "duplicate `no_new` flag"));
                        }
                        no_new = Some(id.span());
                    } else {
                        let expr: Expr = input.parse()?;
                        tokens.push(expr);
                    }
                }
                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                } else if !input.is_empty() {
                    return Err(err(input.span(), "expected `,` between items in #[class(...)]"));
                }
            }
            Ok(())
        })?;
    }

    Ok(ItemClassAttr {
        tokens,
        when_rules,
        no_new,
    })
}

pub fn derive_class_tokens_impl(
    input: &DeriveInput,
    bluth: &TokenStream,
) -> syn::Result<TokenStream> {
    let item_class = parse_item_class_attrs(&input.attrs)?;

    let params: HashSet<&Ident> = input
        .generics
        .params
        .iter()
        .filter_map(|p| match p {
            GenericParam::Type(tp) => Some(&tp.ident),
            _ => None,
        })
        .collect();
    let mut bounds: Vec<WherePredicate> = Vec::new();

    let mut new_and_default = TokenStream::new();
    let body = match &input.data {
        Data::Struct(data) => {
            if !matches!(data.fields, Fields::Named(_))
                && let Some(rule) = item_class.when_rules.first()
            {
                return Err(err(
                    rule.span,
                    "`when(...)` requires a struct with named fields",
                ));
            }
            if item_class.no_new.is_none() {
                new_and_default = synthesize_constructors(input, &data.fields)?;
            }
            emit_fields_body(
                quote!(Self),
                &data.fields,
                &item_class.tokens,
                &item_class.when_rules,
                &params,
                &mut bounds,
                bluth,
                false,
            )?
        }
        Data::Enum(data) => {
            if let Some(nspan) = item_class.no_new {
                return Err(err(nspan, "`no_new` can only be used on a struct"));
            }
            if let Some(rule) = item_class.when_rules.first() {
                return Err(err(
                    rule.span,
                    "`when(...)` on an enum must be placed on a named-field variant",
                ));
            }
            if data.variants.is_empty() {
                quote!(match *self {})
            } else {
                let mut arms = Vec::with_capacity(data.variants.len());
                for variant in &data.variants {
                    let vident = &variant.ident;
                    let vclass = parse_item_class_attrs(&variant.attrs)?;
                    if let Some(nspan) = vclass.no_new {
                        return Err(err(nspan, "`no_new` cannot be used on enum variants"));
                    }
                    if !matches!(variant.fields, Fields::Named(_))
                        && let Some(rule) = vclass.when_rules.first()
                    {
                        return Err(err(
                            rule.span,
                            "`when(...)` requires a variant with named fields",
                        ));
                    }
                    let mut all_tokens = item_class.tokens.clone();
                    all_tokens.extend(vclass.tokens);

                    let path = quote!(Self::#vident);
                    let (pat, stmts) = emit_fields_arm(
                        path,
                        &variant.fields,
                        &all_tokens,
                        &vclass.when_rules,
                        &params,
                        &mut bounds,
                        bluth,
                        true,
                    )?;
                    arms.push(quote!(#pat => { #stmts }));
                }
                quote!(match self { #(#arms)* })
            }
        }
        Data::Union(u) => {
            return Err(err(
                u.union_token.span(),
                "ClassTokens cannot be derived for unions",
            ));
        }
    };

    let name = &input.ident;
    let mut generics = input.generics.clone();
    if !bounds.is_empty() {
        generics.make_where_clause().predicates.extend(bounds);
    }
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    Ok(quote! {
        #new_and_default

        impl #impl_generics #bluth::attr::ClassTokens for #name #ty_generics #where_clause {
            fn write_class_tokens(
                &self,
                __bluth_list: &mut #bluth::attr::ClassList<'_, '_>,
            ) -> ::core::fmt::Result {
                #body
            }
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_fields_body(
    path: TokenStream,
    fields: &Fields,
    base_tokens: &[Expr],
    when_rules: &[WhenRule],
    params: &HashSet<&Ident>,
    bounds: &mut Vec<WherePredicate>,
    bluth: &TokenStream,
    is_enum_variant: bool,
) -> syn::Result<TokenStream> {
    let (pat, stmts) = emit_fields_arm(
        path,
        fields,
        base_tokens,
        when_rules,
        params,
        bounds,
        bluth,
        is_enum_variant,
    )?;
    if matches!(fields, Fields::Unit) {
        Ok(stmts)
    } else {
        Ok(quote!(let #pat = self; #stmts))
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_fields_arm(
    path: TokenStream,
    fields: &Fields,
    base_tokens: &[Expr],
    when_rules: &[WhenRule],
    params: &HashSet<&Ident>,
    bounds: &mut Vec<WherePredicate>,
    bluth: &TokenStream,
    is_enum_variant: bool,
) -> syn::Result<(TokenStream, TokenStream)> {
    let mut stmts = Vec::new();
    for expr in base_tokens {
        stmts.push(quote! {
            let __bluth_c = #expr;
            #bluth::attr::ClassTokens::write_class_tokens(&__bluth_c, __bluth_list)?;
        });
    }

    let is_tuple = matches!(fields, Fields::Unnamed(_));
    let mut pat_items = Vec::new();

    for (idx, field) in fields.iter().enumerate() {
        if is_enum_variant
            && let Some(da) = field.attrs.iter().find(|a| a.path().is_ident("default"))
        {
            return Err(err(
                da.span(),
                "#[default(...)] is only supported on named struct fields",
            ));
        }

        let mut data_attr: Option<&Attribute> = None;
        for a in &field.attrs {
            if a.path().is_ident("data") {
                if data_attr.is_some() {
                    return Err(err(a.span(), "duplicate #[data] attribute"));
                }
                if !matches!(a.meta, Meta::Path(_)) {
                    return Err(err(a.span(), "#[data] does not take arguments"));
                }
                data_attr = Some(a);
            }
        }
        let bool_class = parse_bool_class_attrs(&field.attrs)?;

        let bind = format_ident!("__bluth_f{idx}");
        if let Some(a) = data_attr {
            if is_tuple {
                return Err(err(a.span(), "#[data] cannot be used on tuple fields"));
            }
            if bool_class.is_some() {
                return Err(err(a.span(), "#[data] cannot be combined with #[class(...)]"));
            }
            if let Some(fname) = &field.ident {
                pat_items.push(quote!(#fname: _));
            }
            continue;
        }

        match &field.ident {
            Some(fname) => pat_items.push(quote!(#fname: #bind)),
            None => pat_items.push(quote!(#bind)),
        }

        if let Some(bc) = bool_class {
            stmts.push(emit_bool_class(&quote!(#bind), &bc, bluth));
        } else {
            let ty = &field.ty;
            if !params.is_empty() && type_mentions_param(ty, params) {
                bounds.push(parse_quote!(#ty: #bluth::attr::ClassTokens));
            }
            stmts.push(quote! {
                #bluth::attr::ClassTokens::write_class_tokens(#bind, __bluth_list)?;
            });
        }
    }

    for rule in when_rules {
        stmts.push(emit_when_rule(&path, rule, bluth));
    }

    let pat = match fields {
        Fields::Named(_) => quote!(#path { #(#pat_items),* }),
        Fields::Unnamed(_) => quote!(#path(#(#pat_items),*)),
        Fields::Unit => path,
    };

    Ok((pat, quote!(#(#stmts)* ::core::result::Result::Ok(()))))
}

fn synthesize_constructors(input: &DeriveInput, fields: &Fields) -> syn::Result<TokenStream> {
    let Fields::Named(named) = fields else {
        for field in fields {
            if let Some(a) = field.attrs.iter().find(|a| a.path().is_ident("default")) {
                return Err(err(
                    a.span(),
                    "#[default(...)] is only supported on named struct fields",
                ));
            }
        }
        return Ok(TokenStream::new());
    };

    struct FieldEntry<'a> {
        ident: &'a Ident,
        ty: &'a Type,
        default_spec: Option<FieldDefaultSpec>,
    }

    let mut entries = Vec::with_capacity(named.named.len());
    let mut has_any_default = false;

    for field in &named.named {
        let ident = field.ident.as_ref().unwrap();
        let default_spec = parse_field_default(&field.attrs)?;
        if default_spec.is_some() {
            has_any_default = true;
        }
        entries.push(FieldEntry {
            ident,
            ty: &field.ty,
            default_spec,
        });
    }

    if !has_any_default {
        return Ok(TokenStream::new());
    }

    let required: Vec<&FieldEntry<'_>> = entries
        .iter()
        .filter(|e| e.default_spec.is_none())
        .collect();

    let all_type_params: HashSet<&Ident> = input
        .generics
        .params
        .iter()
        .filter_map(|p| match p {
            GenericParam::Type(tp) => Some(&tp.ident),
            _ => None,
        })
        .collect();
    let mut req_type_params: HashSet<&Ident> = HashSet::new();
    for param in &all_type_params {
        let mut single = HashSet::new();
        single.insert(*param);
        if required.iter().any(|r| type_mentions_param(r.ty, &single)) {
            req_type_params.insert(*param);
        }
    }

    let mut impl_params: Vec<GenericParam> = Vec::new();
    let mut ty_args: Vec<TokenStream> = Vec::new();
    let mut substituted: HashMap<&Ident, &Type> = HashMap::new();

    for param in &input.generics.params {
        match param {
            GenericParam::Type(tp) => {
                if !req_type_params.contains(&tp.ident)
                    && let Some(default_ty) = &tp.default
                {
                    substituted.insert(&tp.ident, default_ty);
                    ty_args.push(quote!(#default_ty));
                    continue;
                }
                let mut clean = tp.clone();
                clean.default = None;
                clean.eq_token = None;
                impl_params.push(GenericParam::Type(clean));
                let id = &tp.ident;
                ty_args.push(quote!(#id));
            }
            GenericParam::Lifetime(lt) => {
                impl_params.push(GenericParam::Lifetime(lt.clone()));
                let l = &lt.lifetime;
                ty_args.push(quote!(#l));
            }
            GenericParam::Const(cp) => {
                let mut clean = cp.clone();
                clean.default = None;
                clean.eq_token = None;
                impl_params.push(GenericParam::Const(clean));
                let id = &cp.ident;
                ty_args.push(quote!(#id));
            }
        }
    }

    let remaining_type_params: HashSet<&Ident> = impl_params
        .iter()
        .filter_map(|p| match p {
            GenericParam::Type(tp) => Some(&tp.ident),
            _ => None,
        })
        .collect();

    let mut extra_bounds: Vec<WherePredicate> = Vec::new();
    for entry in &entries {
        if matches!(entry.default_spec, Some(FieldDefaultSpec::DefaultTrait))
            && !remaining_type_params.is_empty()
            && type_mentions_param(entry.ty, &remaining_type_params)
        {
            let ty = entry.ty;
            extra_bounds.push(parse_quote!(#ty: ::core::default::Default));
        }
    }

    let mut where_clause = input.generics.where_clause.clone();
    if !extra_bounds.is_empty() {
        where_clause
            .get_or_insert_with(|| parse_quote!(where))
            .predicates
            .extend(extra_bounds);
    }

    let name = &input.ident;
    let vis = &input.vis;
    let impl_generics = if impl_params.is_empty() {
        quote!()
    } else {
        quote!(<#(#impl_params),*>)
    };
    let ty_generics = if ty_args.is_empty() {
        quote!()
    } else {
        quote!(<#(#ty_args),*>)
    };

    let req_args = required.iter().map(|f| {
        let ident = f.ident;
        let ty = f.ty;
        quote!(#ident: #ty)
    });
    let field_inits = entries.iter().map(|e| {
        let ident = e.ident;
        match &e.default_spec {
            Some(FieldDefaultSpec::Expr(expr)) => quote!(#ident: #expr),
            Some(FieldDefaultSpec::DefaultTrait) => {
                quote!(#ident: ::core::default::Default::default())
            }
            None => quote!(#ident),
        }
    });

    let default_impl = if required.is_empty() {
        quote! {
            impl #impl_generics ::core::default::Default for #name #ty_generics #where_clause {
                fn default() -> Self {
                    Self::new()
                }
            }
        }
    } else {
        quote!()
    };

    let _ = substituted;
    Ok(quote! {
        impl #impl_generics #name #ty_generics #where_clause {
            #[allow(dead_code)]
            #vis fn new(#(#req_args),*) -> Self {
                Self { #(#field_inits),* }
            }
        }

        #default_impl
    })
}

fn parse_field_default(attrs: &[Attribute]) -> syn::Result<Option<FieldDefaultSpec>> {
    let mut found = None;
    for a in attrs.iter().filter(|a| a.path().is_ident("default")) {
        if found.is_some() {
            return Err(err(a.span(), "duplicate #[default] attribute"));
        }
        match &a.meta {
            Meta::Path(_) => found = Some(FieldDefaultSpec::DefaultTrait),
            Meta::List(_) => {
                let expr: Expr = a.parse_args()?;
                found = Some(FieldDefaultSpec::Expr(expr));
            }
            Meta::NameValue(_) => {
                return Err(err(a.span(), "expected #[default] or #[default(expr)]"));
            }
        }
    }
    Ok(found)
}

fn type_mentions_param(ty: &Type, params: &HashSet<&Ident>) -> bool {
    match ty {
        Type::Path(tp) => {
            if let Some(qself) = &tp.qself
                && type_mentions_param(&qself.ty, params)
            {
                return true;
            }
            if tp.qself.is_none()
                && tp.path.leading_colon.is_none()
                && tp.path.segments.len() == 1
                && params.contains(&tp.path.segments[0].ident)
            {
                return true;
            }
            tp.path.segments.iter().any(|seg| match &seg.arguments {
                PathArguments::AngleBracketed(ab) => ab.args.iter().any(|arg| match arg {
                    GenericArgument::Type(t) => type_mentions_param(t, params),
                    GenericArgument::AssocType(at) => type_mentions_param(&at.ty, params),
                    _ => false,
                }),
                PathArguments::Parenthesized(p) => {
                    p.inputs.iter().any(|t| type_mentions_param(t, params))
                        || matches!(&p.output, syn::ReturnType::Type(_, t) if type_mentions_param(t, params))
                }
                PathArguments::None => false,
            })
        }
        Type::Reference(r) => type_mentions_param(&r.elem, params),
        Type::Slice(s) => type_mentions_param(&s.elem, params),
        Type::Array(a) => type_mentions_param(&a.elem, params),
        Type::Tuple(t) => t.elems.iter().any(|e| type_mentions_param(e, params)),
        Type::Paren(p) => type_mentions_param(&p.elem, params),
        Type::Group(g) => type_mentions_param(&g.elem, params),
        Type::Ptr(p) => type_mentions_param(&p.elem, params),
        _ => false,
    }
}
