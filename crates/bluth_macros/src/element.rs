use std::collections::HashSet;

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::parse::{ParseStream, discouraged::Speculative};
use syn::spanned::Spanned;
use syn::{
    Attribute, Data, DeriveInput, Expr, Fields, GenericArgument, GenericParam, Ident, LitInt,
    LitStr, Meta, PathArguments, Token, Type, WherePredicate, parse_quote,
};

const VOID_TAGS: &str = "area base br col embed hr img input link meta source track wbr";

const VALUE_ATTRS: &str = "\
id href src name value placeholder rel charset content lang datetime action method target alt \
title role style property tabindex width height rows cols min max step pattern autocomplete \
inputmode enctype integrity crossorigin loading accept colspan rowspan dir download form \
maxlength minlength media popover popovertarget referrerpolicy scope size sizes slot spellcheck \
srcset start wrap";

const BOOL_ATTRS: &str = "\
disabled checked selected required readonly multiple hidden open autofocus defer novalidate \
allowfullscreen autoplay controls default formnovalidate inert ismap muted nomodule playsinline \
reversed";

const DATASTAR_EXACT: &str = "\
data-signals=signals data-bind=bind data-indicator=indicator data-init=init data-text=text \
data-show=show data-effect=effect data-ignore=ignore data-ignore-morph=ignore_morph \
data-preserve-attr=preserve_attr";

const DATASTAR_PREFIX: &str = "\
data-on:=On data-on-interval=on_interval data-signals:=signals data-bind:=bind \
data-indicator:=indicator data-init:=init data-class:=class_when data-computed:=computed";

#[derive(Clone)]
enum TagSpec {
    Html(Ident, bool),
    Custom(String, Span),
}

impl TagSpec {
    fn is_void(&self) -> bool {
        matches!(self, Self::Html(_, true))
    }
    fn span(&self) -> Span {
        match self {
            Self::Html(id, _) => id.span(),
            Self::Custom(_, s) => *s,
        }
    }
}

#[derive(Clone)]
enum AttrKind {
    Class,
    Value(&'static str),
    Bool(&'static str),
    Aria(String),
    Data(String),
}

#[derive(Clone)]
enum AttrSpec {
    Named(String, AttrKind, bool, TokenStream, Span),
    Expr(TokenStream, Span),
}

impl AttrSpec {
    fn span(&self) -> Span {
        match self {
            Self::Named(_, _, _, _, s) | Self::Expr(_, s) => *s,
        }
    }
}

struct Emit<'a> {
    bluth: &'a TokenStream,
    params: HashSet<&'a Ident>,
    bounds: Vec<WherePredicate>,
}

fn err(span: Span, msg: impl std::fmt::Display) -> syn::Error {
    syn::Error::new(span, msg)
}

pub fn derive_element_impl(input: &DeriveInput, bluth: &TokenStream) -> syn::Result<TokenStream> {
    let tag = parse_item_tag(&input.attrs)?;
    let attrs = parse_attr_list(&input.attrs)?;
    if tag.is_none() && !attrs.is_empty() {
        return Err(err(
            attrs[0].span(),
            "#[attr(...)] requires #[element(...)]",
        ));
    }

    let params = input
        .generics
        .params
        .iter()
        .filter_map(|p| match p {
            GenericParam::Type(tp) => Some(&tp.ident),
            _ => None,
        })
        .collect();
    let mut emit = Emit {
        bluth,
        params,
        bounds: Vec::new(),
    };

    let body = match &input.data {
        Data::Struct(data) => {
            let (pat, render) = emit.fields(quote!(Self), &data.fields, tag.as_ref(), &attrs)?;
            if matches!(data.fields, Fields::Unit) {
                render
            } else {
                quote!(let #pat = self; #render)
            }
        }
        Data::Enum(data) => {
            if tag.is_some() {
                emit.attrs(&attrs)?;
            }
            if data.variants.is_empty() {
                quote!(match *self {})
            } else {
                let mut arms = Vec::with_capacity(data.variants.len());
                for v in &data.variants {
                    let vident = &v.ident;
                    let vtag = parse_item_tag(&v.attrs)?;
                    let vattrs = parse_attr_list(&v.attrs)?;
                    let path = quote!(Self::#vident);
                    let (pat, render) = match (&tag, &vtag) {
                        (Some(outer), Some(inner)) => {
                            if outer.is_void() {
                                return Err(err(
                                    inner.span(),
                                    "void element cannot wrap inner element",
                                ));
                            }
                            let (pat, inner_render) =
                                emit.fields(path, &v.fields, Some(inner), &vattrs)?;
                            let outer_attrs = emit.attrs(&attrs)?;
                            let child = quote!(#bluth::__private::InlineHtml(|__bluth_f: &mut ::core::fmt::Formatter<'_>| -> ::core::fmt::Result { #inner_render }));
                            (pat, emit.tag(outer, outer_attrs, Some(child)))
                        }
                        (Some(outer), None) => {
                            let mut combined = attrs.clone();
                            combined.extend(vattrs);
                            emit.fields(path, &v.fields, Some(outer), &combined)?
                        }
                        (None, _) => emit.fields(path, &v.fields, vtag.as_ref(), &vattrs)?,
                    };
                    arms.push(quote!(#pat => { #render }));
                }
                quote!(match self { #(#arms)* })
            }
        }
        Data::Union(u) => {
            return Err(err(
                u.union_token.span(),
                "Element cannot be derived for unions",
            ));
        }
    };

    let name = &input.ident;
    let mut generics = input.generics.clone();
    if !emit.bounds.is_empty() {
        generics.make_where_clause().predicates.extend(emit.bounds);
    }
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    Ok(quote! {
        impl #impl_generics #bluth::Html for #name #ty_generics #where_clause {
            fn write_html(&self, __bluth_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { #body }
        }
        impl #impl_generics ::core::fmt::Display for #name #ty_generics #where_clause {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #bluth::Html::write_html(self, f)
            }
        }
    })
}

impl Emit<'_> {
    fn push_bound(&mut self, ty: &Type, tr: TokenStream) {
        if !self.params.is_empty() && type_mentions_param(ty, &self.params) {
            self.bounds.push(parse_quote!(#ty: #tr));
        }
    }

    fn fields(
        &mut self,
        path: TokenStream,
        fields: &Fields,
        tag: Option<&TagSpec>,
        base_attrs: &[AttrSpec],
    ) -> syn::Result<(TokenStream, TokenStream)> {
        if tag.is_none() && !base_attrs.is_empty() {
            return Err(err(
                base_attrs[0].span(),
                "#[attr(...)] requires #[element(...)]",
            ));
        }
        let bluth = self.bluth;
        let is_tuple = matches!(fields, Fields::Unnamed(_));
        let mut pat_items = Vec::new();
        let mut attr_specs = base_attrs.to_vec();
        let mut children = Vec::new();

        for (idx, field) in fields.iter().enumerate() {
            let mut el_attr: Option<Option<TagSpec>> = None;
            let mut attrs = Vec::new();
            let mut data_attr: Option<&Attribute> = None;

            for a in &field.attrs {
                if a.path().is_ident("element") {
                    if el_attr.is_some() {
                        return Err(err(a.span(), "duplicate #[element] attribute"));
                    }
                    el_attr = Some(match &a.meta {
                        Meta::Path(_) => None,
                        Meta::List(_) => Some(a.parse_args_with(parse_tag_spec)?),
                        Meta::NameValue(_) => {
                            return Err(err(a.span(), "expected #[element] or #[element(tag)]"));
                        }
                    });
                } else if a.path().is_ident("attr") {
                    attrs.push(a);
                } else if a.path().is_ident("data") {
                    if data_attr.is_some() {
                        return Err(err(a.span(), "duplicate #[data] attribute"));
                    }
                    if !matches!(a.meta, Meta::Path(_)) {
                        return Err(err(a.span(), "#[data] does not take arguments"));
                    }
                    data_attr = Some(a);
                }
            }

            let bind = format_ident!("__bluth_f{idx}");
            match &field.ident {
                Some(fname) if data_attr.is_some() => pat_items.push(quote!(#fname)),
                Some(fname) => pat_items.push(quote!(#fname: #bind)),
                None => pat_items.push(quote!(#bind)),
            }

            if let Some(a) = data_attr {
                if is_tuple {
                    return Err(err(a.span(), "#[data] cannot be used on tuple fields"));
                }
                if el_attr.is_some() || !attrs.is_empty() {
                    return Err(err(
                        a.span(),
                        "#[data] cannot be combined with #[element] or #[attr]",
                    ));
                }
            } else if let Some(maybe_tag) = el_attr {
                if tag.is_some_and(TagSpec::is_void) {
                    return Err(err(field.span(), "void element cannot have children"));
                }
                match maybe_tag {
                    None => {
                        if let Some(a) = attrs.first() {
                            return Err(err(a.span(), "#[attr(...)] requires #[element(tag)]"));
                        }
                        self.push_bound(&field.ty, quote!(#bluth::Html));
                        children.push(quote!(#bluth::Html::write_html(#bind, __bluth_f)?;));
                    }
                    Some(ftag) => {
                        let fspecs = parse_attr_list(&field.attrs)?;
                        let fa = self.attrs(&fspecs)?;
                        if ftag.is_void() {
                            let call = self.tag(&ftag, fa, None);
                            children.push(quote!(#bluth::__private::assert_unit(#bind); #call?;));
                        } else {
                            self.push_bound(&field.ty, quote!(#bluth::Html));
                            let call = self.tag(&ftag, fa, Some(quote!(#bind)));
                            children.push(quote!(#call?;));
                        }
                    }
                }
            } else if let Some(first) = attrs.first() {
                if tag.is_none() {
                    return Err(err(first.span(), "#[attr] field requires #[element(...)]"));
                }
                if attrs.len() > 1 {
                    return Err(err(attrs[1].span(), "duplicate #[attr] role on field"));
                }
                match &first.meta {
                    Meta::Path(_) => {
                        self.push_bound(&field.ty, quote!(#bluth::Attrs));
                        attr_specs.push(AttrSpec::Expr(quote!(#bind), field.span()));
                    }
                    Meta::List(_) => {
                        let (key, kind, optional) =
                            first.parse_args_with(parse_field_named_attr)?;
                        let target = if optional {
                            unwrap_option(&field.ty)
                        } else {
                            Some(&field.ty)
                        };
                        if let Some(ty) = target {
                            match &kind {
                                AttrKind::Class => {
                                    self.push_bound(ty, quote!(#bluth::attr::ClassTokens))
                                }
                                AttrKind::Bool(_) => {}
                                _ => self.push_bound(ty, quote!(::core::fmt::Display)),
                            }
                        }
                        let expr = if matches!(kind, AttrKind::Bool(_)) {
                            quote!({ let __bluth_b: &bool = #bind; *__bluth_b })
                        } else {
                            quote!(#bind)
                        };
                        attr_specs.push(AttrSpec::Named(key, kind, optional, expr, field.span()));
                    }
                    Meta::NameValue(_) => {
                        return Err(err(first.span(), "expected #[attr] or #[attr(name)]"));
                    }
                }
            } else {
                return Err(err(
                    field.span(),
                    "field must declare a role: #[element], #[element(tag)], #[attr], #[attr(name)], or #[data]",
                ));
            }
        }

        let pat = match fields {
            Fields::Named(_) => quote!(#path { #(#pat_items),* }),
            Fields::Unnamed(_) => quote!(#path(#(#pat_items),*)),
            Fields::Unit => path,
        };
        let render = match tag {
            None => quote!(#(#children)* ::core::result::Result::Ok(())),
            Some(tag) => {
                let attrs_expr = self.attrs(&attr_specs)?;
                if tag.is_void() {
                    self.tag(tag, attrs_expr, None)
                } else {
                    let kids = if children.is_empty() {
                        quote!(())
                    } else {
                        quote!(#bluth::__private::InlineHtml(|__bluth_f: &mut ::core::fmt::Formatter<'_>| -> ::core::fmt::Result { #(#children)* ::core::result::Result::Ok(()) }))
                    };
                    self.tag(tag, attrs_expr, Some(kids))
                }
            }
        };
        Ok((pat, render))
    }

    fn tag(&self, tag: &TagSpec, attrs: TokenStream, kids: Option<TokenStream>) -> TokenStream {
        let bluth = self.bluth;
        let el = match (tag, kids) {
            (TagSpec::Html(ident, true), None) => quote!(#bluth::el::#ident(#attrs)),
            (TagSpec::Html(ident, false), Some(c)) => quote!(#bluth::el::#ident(#attrs, #c)),
            (TagSpec::Custom(name, _), Some(c)) => quote!(#bluth::el::el(#name, #attrs, #c)),
            _ => unreachable!(),
        };
        quote!(#bluth::Html::write_html(&#el, __bluth_f))
    }

    fn attrs(&self, specs: &[AttrSpec]) -> syn::Result<TokenStream> {
        let bluth = self.bluth;
        let mut seen = HashSet::new();
        let mut classes = Vec::new();
        let mut first_class = None;

        for (idx, spec) in specs.iter().enumerate() {
            if let AttrSpec::Named(key, kind, optional, expr, span) = spec {
                if matches!(kind, AttrKind::Class) {
                    first_class.get_or_insert(idx);
                    classes.push(if *optional {
                        quote!(if let ::core::option::Option::Some(__bluth_c) = #expr { #bluth::attr::ClassTokens::write_class_tokens(&__bluth_c, __bluth_w)?; })
                    } else {
                        quote!(let __bluth_c = #expr; #bluth::attr::ClassTokens::write_class_tokens(&__bluth_c, __bluth_w)?;)
                    });
                } else if !seen.insert(key.as_str()) {
                    return Err(err(
                        *span,
                        format!("duplicate attribute `{key}` on element"),
                    ));
                }
            }
        }
        if specs.is_empty() {
            return Ok(quote!(()));
        }

        let mut stmts = Vec::new();
        for (idx, spec) in specs.iter().enumerate() {
            if first_class == Some(idx) {
                stmts.push(quote!(#bluth::Attrs::write_attrs(&#bluth::attr::classes(#bluth::__private::InlineClassTokens(|__bluth_w: &mut #bluth::attr::ClassWriter<'_, '_>| -> ::core::fmt::Result { #(#classes)* ::core::result::Result::Ok(()) })), __bluth_f)?;));
                continue;
            }
            match spec {
                AttrSpec::Named(_, AttrKind::Class, ..) => {}
                AttrSpec::Expr(expr, _) => stmts.push(quote!(let __bluth_a = #expr; #bluth::Attrs::write_attrs(&__bluth_a, __bluth_f)?;)),
                AttrSpec::Named(_, kind, optional, expr, _) => {
                    let build = |v: TokenStream| match kind {
                        AttrKind::Value(f) | AttrKind::Bool(f) => {
                            let id = Ident::new(f, Span::call_site());
                            quote!(#bluth::attr::#id(#v))
                        }
                        AttrKind::Aria(s) => quote!(#bluth::attr::aria(#s, #v)),
                        AttrKind::Data(s) => quote!(#bluth::attr::data(#s, #v)),
                        AttrKind::Class => unreachable!(),
                    };
                    if *optional {
                        let attr = build(quote!(__bluth_v));
                        stmts.push(quote!(if let ::core::option::Option::Some(__bluth_v) = #expr { #bluth::Attrs::write_attrs(&#attr, __bluth_f)?; }));
                    } else {
                        let attr = build(expr.clone());
                        stmts.push(quote!(#bluth::Attrs::write_attrs(&#attr, __bluth_f)?;));
                    }
                }
            }
        }
        Ok(
            quote!(#bluth::__private::InlineAttrs(|__bluth_f: &mut ::core::fmt::Formatter<'_>| -> ::core::fmt::Result { #(#stmts)* ::core::result::Result::Ok(()) })),
        )
    }
}

fn parse_item_tag(attrs: &[Attribute]) -> syn::Result<Option<TagSpec>> {
    let mut tag = None;
    for a in attrs.iter().filter(|a| a.path().is_ident("element")) {
        if tag.is_some() {
            return Err(err(a.span(), "duplicate #[element(...)] attribute"));
        }
        if !matches!(a.meta, Meta::List(_)) {
            return Err(err(
                a.span(),
                "expected #[element(tag)] or #[element(custom = \"my-el\")]",
            ));
        }
        tag = Some(a.parse_args_with(parse_tag_spec)?);
    }
    Ok(tag)
}

fn parse_tag_spec(input: ParseStream<'_>) -> syn::Result<TagSpec> {
    let ident = Ident::parse_any(input)?;
    if ident == "custom" {
        input.parse::<Token![=]>()?;
        let lit: LitStr = input.parse()?;
        if !input.is_empty() {
            return Err(err(input.span(), "unexpected tokens in #[element(...)]"));
        }
        let name = lit.value();
        let valid = !name.is_empty()
            && name.as_bytes()[0].is_ascii_lowercase()
            && name.contains('-')
            && name.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
            });
        return valid
            .then(|| TagSpec::Custom(name, lit.span()))
            .ok_or_else(|| err(lit.span(), "invalid custom element name"));
    }
    if !input.is_empty() {
        return Err(err(input.span(), "unexpected tokens in #[element(...)]"));
    }
    let is_void = VOID_TAGS.split_whitespace().any(|t| ident == t);
    Ok(TagSpec::Html(ident, is_void))
}

fn parse_attr_list(attrs: &[Attribute]) -> syn::Result<Vec<AttrSpec>> {
    let mut out = Vec::new();
    for a in attrs.iter().filter(|a| a.path().is_ident("attr")) {
        if !matches!(a.meta, Meta::List(_)) {
            return Err(err(a.span(), "expected #[attr(...)]"));
        }
        out.extend(a.parse_args_with(parse_attr_items)?);
    }
    Ok(out)
}

fn parse_attr_items(input: ParseStream<'_>) -> syn::Result<Vec<AttrSpec>> {
    if input.is_empty() {
        return Err(err(input.span(), "#[attr(...)] cannot be empty"));
    }
    let mut out = Vec::new();
    while !input.is_empty() {
        out.push(parse_one_attr(input)?);
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        } else if !input.is_empty() {
            return Err(err(input.span(), "expected `,` between attributes"));
        }
    }
    Ok(out)
}

fn parse_one_attr(input: ParseStream<'_>) -> syn::Result<AttrSpec> {
    let fork = input.fork();
    if let Ok((key, span)) = parse_attr_name(&fork) {
        let opt = fork
            .peek(Token![?])
            .then(|| fork.parse::<Token![?]>())
            .transpose()?
            .is_some();
        if fork.peek(Token![=]) && !fork.peek(Token![==]) {
            fork.parse::<Token![=]>()?;
            input.advance_to(&fork);
            let expr: Expr = input.parse()?;
            let kind = classify_attr(&key, opt, span)?;
            return Ok(AttrSpec::Named(key, kind, opt, quote!(#expr), span));
        }
    }
    let bare = input.fork();
    if let Ok(id) = Ident::parse_any(&bare)
        && (bare.is_empty() || bare.peek(Token![,]))
        && bool_attr_fn(&id.to_string()).is_some()
    {
        return Err(err(
            id.span(),
            format!("boolean attribute `{id}` requires a value, e.g. `{id} = true`"),
        ));
    }
    let expr: Expr = input.parse()?;
    let span = expr.span();
    Ok(AttrSpec::Expr(quote!(#expr), span))
}

fn parse_field_named_attr(input: ParseStream<'_>) -> syn::Result<(String, AttrKind, bool)> {
    let (key, span) = parse_attr_name(input)?;
    let opt = input
        .peek(Token![?])
        .then(|| input.parse::<Token![?]>())
        .transpose()?
        .is_some();
    if !input.is_empty() {
        return Err(err(
            input.span(),
            "expected #[attr(name)] or #[attr(name?)]",
        ));
    }
    Ok((key.clone(), classify_attr(&key, opt, span)?, opt))
}

fn parse_attr_name(input: ParseStream<'_>) -> syn::Result<(String, Span)> {
    let first = Ident::parse_any(input)?;
    let span = first.span();
    let mut name = first.to_string();
    while input.peek(Token![-])
        || (name.starts_with("data-")
            && ((input.peek(Token![:]) && !input.peek(Token![::])) || input.peek(Token![.])))
    {
        let sep = if input.peek(Token![-]) {
            input.parse::<Token![-]>()?;
            '-'
        } else if input.peek(Token![:]) {
            input.parse::<Token![:]>()?;
            ':'
        } else {
            input.parse::<Token![.]>()?;
            '.'
        };
        name.push(sep);
        if input.peek(LitInt) {
            name.push_str(&input.parse::<LitInt>()?.to_string());
        } else {
            name.push_str(&Ident::parse_any(input)?.to_string());
        }
    }
    Ok((name, span))
}

fn classify_attr(name: &str, optional: bool, span: Span) -> syn::Result<AttrKind> {
    if name == "class" {
        return Ok(AttrKind::Class);
    }
    if let Some(f) = bool_attr_fn(name) {
        return (!optional).then_some(AttrKind::Bool(f)).ok_or_else(|| {
            err(
                span,
                format!("boolean attribute `{name}` takes `bool`, not `Option`"),
            )
        });
    }
    if let Some(f) = value_attr_fn(name) {
        return Ok(AttrKind::Value(f));
    }
    let ok = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
    };
    if let Some(s) = name.strip_prefix("aria-") {
        return ok(s)
            .then(|| AttrKind::Aria(s.to_owned()))
            .ok_or_else(|| err(span, format!("invalid aria attribute `{name}`")));
    }
    if let Some(s) = name.strip_prefix("data-") {
        if let Some(rep) = datastar_replacement(name) {
            return Err(err(
                span,
                format!(
                    "raw Datastar attribute `{name}` is rejected; use `bluth::datastar::{rep}`"
                ),
            ));
        }
        return ok(s)
            .then(|| AttrKind::Data(s.to_owned()))
            .ok_or_else(|| err(span, format!("invalid data attribute `{name}`")));
    }
    Err(err(
        span,
        format!(
            "unknown HTML attribute `{name}`; use a standard HTML5 attribute, `aria-*`, `data-*`, or `bluth::attr::custom(...)`"
        ),
    ))
}

fn value_attr_fn(name: &str) -> Option<&'static str> {
    match name {
        "type" => Some("kind"),
        "for" => Some("for_"),
        "as" => Some("as_"),
        "http-equiv" => Some("http_equiv"),
        "accept-charset" => Some("accept_charset"),
        _ => VALUE_ATTRS.split_whitespace().find(|&a| a == name),
    }
}

fn bool_attr_fn(name: &str) -> Option<&'static str> {
    match name {
        "async" => Some("async_"),
        "loop" => Some("loop_"),
        _ => BOOL_ATTRS.split_whitespace().find(|&a| a == name),
    }
}

fn datastar_replacement(name: &str) -> Option<&'static str> {
    let find = |table: &'static str, pred: fn(&str, &str) -> bool| {
        table
            .split_whitespace()
            .filter_map(|p| p.split_once('='))
            .find(|(k, _)| pred(name, k))
            .map(|(_, v)| v)
    };
    find(DATASTAR_EXACT, |n, k| n == k).or_else(|| find(DATASTAR_PREFIX, |n, k| n.starts_with(k)))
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

fn type_mentions_param(ty: &Type, params: &HashSet<&Ident>) -> bool {
    match ty {
        Type::Path(tp) => {
            tp.qself.as_ref().is_some_and(|q| type_mentions_param(&q.ty, params))
                || (tp.qself.is_none() && tp.path.leading_colon.is_none() && tp.path.segments.first().is_some_and(|s| params.contains(&s.ident)))
                || tp.path.segments.iter().any(|s| match &s.arguments {
                    PathArguments::AngleBracketed(ab) => ab.args.iter().any(|a| match a {
                        GenericArgument::Type(t) => type_mentions_param(t, params),
                        GenericArgument::AssocType(a) => type_mentions_param(&a.ty, params),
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
        Type::Group(g) => type_mentions_param(&g.elem, params),
        Type::Paren(p) => type_mentions_param(&p.elem, params),
        Type::Ptr(p) => type_mentions_param(&p.elem, params),
        _ => false,
    }
}
