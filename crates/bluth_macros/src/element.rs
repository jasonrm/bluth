use std::collections::HashSet;

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::parse::{ParseStream, discouraged::Speculative};
use syn::spanned::Spanned;
use syn::{
    Attribute, Data, DeriveInput, Expr, Fields, GenericArgument, GenericParam, Ident, Lit, LitInt,
    LitStr, Meta, PathArguments, Token, Type, WherePredicate, parse_quote,
};

const VOID_TAGS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

const HTML_TAGS: &[&str] = &[
    "html", "head", "body", "title", "script", "style", "noscript", "main", "header", "footer",
    "nav", "section", "article", "aside", "div", "span", "p", "h1", "h2", "h3", "h4", "h5", "h6",
    "ul", "ol", "li", "dl", "dt", "dd", "a", "button", "form", "fieldset", "legend", "label",
    "select", "optgroup", "option", "textarea", "output", "progress", "meter", "table", "caption",
    "colgroup", "thead", "tbody", "tfoot", "tr", "th", "td", "pre", "code", "blockquote", "figure",
    "figcaption", "strong", "em", "b", "i", "u", "s", "small", "mark", "sub", "sup", "time",
    "abbr", "cite", "kbd", "samp", "var", "dialog", "details", "summary", "menu", "template",
    "slot", "iframe", "video", "audio", "picture", "canvas",
];

const SVG_TAGS: &[&str] = &[
    "svg",
    "g",
    "path",
    "circle",
    "rect",
    "line",
    "polyline",
    "polygon",
    "ellipse",
    "defs",
    "use",
    "text",
    "tspan",
    "clipPath",
    "mask",
    "linearGradient",
    "radialGradient",
    "stop",
    "symbol",
];

const GLOBAL_VALUE_ATTRS: &[&str] = &[
    "id",
    "class",
    "title",
    "role",
    "style",
    "lang",
    "dir",
    "tabindex",
    "slot",
    "popover",
    "spellcheck",
    "inputmode",
    "draggable",
    "autocorrect",
    "autocapitalize",
    "enterkeyhint",
    "contenteditable",
    "translate",
    "nonce",
];

const GLOBAL_BOOL_ATTRS: &[&str] = &["hidden", "autofocus", "inert"];

const SVG_ATTRS: &[&str] = &[
    "viewBox",
    "xmlns",
    "width",
    "height",
    "d",
    "fill",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "cx",
    "cy",
    "r",
    "rx",
    "ry",
    "x",
    "y",
    "x1",
    "y1",
    "x2",
    "y2",
    "points",
    "transform",
    "opacity",
    "preserveAspectRatio",
    "offset",
    "stop-color",
    "stop-opacity",
    "clip-path",
    "mask",
    "fill-rule",
    "clip-rule",
    "href",
];

const ALL_VALUE_ATTRS: &[&str] = &[
    "id",
    "class",
    "href",
    "src",
    "name",
    "value",
    "placeholder",
    "rel",
    "charset",
    "content",
    "lang",
    "datetime",
    "action",
    "method",
    "target",
    "alt",
    "title",
    "role",
    "style",
    "property",
    "http-equiv",
    "type",
    "for",
    "tabindex",
    "width",
    "height",
    "rows",
    "cols",
    "min",
    "max",
    "step",
    "pattern",
    "autocomplete",
    "inputmode",
    "enctype",
    "integrity",
    "crossorigin",
    "loading",
    "accept",
    "accept-charset",
    "as",
    "colspan",
    "rowspan",
    "dir",
    "download",
    "form",
    "maxlength",
    "minlength",
    "media",
    "popover",
    "popovertarget",
    "referrerpolicy",
    "scope",
    "size",
    "sizes",
    "slot",
    "spellcheck",
    "srcset",
    "start",
    "wrap",
    "draggable",
    "autocorrect",
    "autocapitalize",
    "enterkeyhint",
    "contenteditable",
    "translate",
    "nonce",
    // SVG
    "viewBox",
    "xmlns",
    "d",
    "fill",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "cx",
    "cy",
    "r",
    "rx",
    "ry",
    "x",
    "y",
    "x1",
    "y1",
    "x2",
    "y2",
    "points",
    "transform",
    "opacity",
    "preserveAspectRatio",
    "offset",
    "stop-color",
    "stop-opacity",
    "clip-path",
    "mask",
    "fill-rule",
    "clip-rule",
];

const ALL_BOOL_ATTRS: &[&str] = &[
    "disabled",
    "checked",
    "selected",
    "required",
    "readonly",
    "multiple",
    "hidden",
    "open",
    "autofocus",
    "async",
    "defer",
    "novalidate",
    "allowfullscreen",
    "autoplay",
    "controls",
    "default",
    "formnovalidate",
    "inert",
    "ismap",
    "loop",
    "muted",
    "nomodule",
    "playsinline",
    "reversed",
];

const DATASTAR_EXACT: &[(&str, &str)] = &[
    ("data-signals", "signals"),
    ("data-bind", "bind"),
    ("data-indicator", "indicator"),
    ("data-init", "init"),
    ("data-text", "text"),
    ("data-show", "show"),
    ("data-class", "classes_when"),
    ("data-effect", "effect"),
    ("data-ignore", "ignore"),
    ("data-ignore-morph", "ignore_morph"),
    ("data-preserve-attr", "preserve_attr"),
    ("data-ref", "ref_"),
    ("data-json-signals", "JsonSignals"),
    ("data-on-signal-patch", "OnSignalPatch"),
    ("data-on-signal-patch-filter", "OnSignalPatchFilter"),
    ("data-nonce", "nonce"),
];

const DATASTAR_PREFIX: &[(&str, &str)] = &[
    ("data-on:", "On"),
    ("data-on-interval", "OnInterval"),
    ("data-on-intersect", "OnIntersect"),
    ("data-on-signal-patch", "OnSignalPatch"),
    ("data-json-signals", "JsonSignals"),
    ("data-signals:", "signals"),
    ("data-signals__", "InitialSignals"),
    ("data-bind:", "Bind"),
    ("data-indicator:", "indicator"),
    ("data-init:", "Init"),
    ("data-init__", "Init"),
    ("data-ignore__", "Ignore"),
    ("data-class:", "class_when"),
    ("data-attr:", "attr"),
    ("data-style:", "style"),
    ("data-computed:", "computed"),
];

const INPUT_TYPES: &[&str] = &[
    "button",
    "checkbox",
    "color",
    "date",
    "datetime-local",
    "email",
    "file",
    "hidden",
    "image",
    "month",
    "number",
    "password",
    "radio",
    "range",
    "reset",
    "search",
    "submit",
    "tel",
    "text",
    "time",
    "url",
    "week",
];

#[derive(Clone)]
enum TagSpec {
    Html {
        tag: String,
        fn_name: &'static str,
        is_void: bool,
        is_svg: bool,
        span: Span,
    },
    Custom {
        name: String,
        span: Span,
    },
}

impl TagSpec {
    fn is_void(&self) -> bool {
        matches!(self, Self::Html { is_void: true, .. })
    }

    fn is_html_root(&self) -> bool {
        matches!(self, Self::Html { tag, .. } if tag == "html")
    }

    fn tag_name(&self) -> &str {
        match self {
            Self::Html { tag, .. } => tag.as_str(),
            Self::Custom { name, .. } => name.as_str(),
        }
    }

    fn span(&self) -> Span {
        match self {
            Self::Html { span, .. } | Self::Custom { span, .. } => *span,
        }
    }

    fn size_overhead(&self) -> usize {
        let len = self.tag_name().len();
        if self.is_void() { len + 2 } else { len * 2 + 5 }
    }
}

#[derive(Clone)]
enum AttrKind {
    Class,
    Value(&'static str),
    Bool(&'static str),
    Aria(String),
    Data(String),
    Signals,
}

use crate::class_tokens::{
    WhenRule, emit_bool_class, emit_when_rule, parse_bool_class_attrs, parse_when_rule,
    peek_when_rule,
};

#[derive(Clone)]
enum AttrSpec {
    Named {
        key: String,
        kind: AttrKind,
        expr: TokenStream,
        lit_str: Option<(String, Span)>,
        span: Span,
    },
    Expr {
        expr: TokenStream,
        span: Span,
    },
    ClassStmt {
        stmt: TokenStream,
        span: Span,
    },
    ClassWhen(WhenRule),
}

impl AttrSpec {
    fn span(&self) -> Span {
        match self {
            Self::Named { span, .. } | Self::Expr { span, .. } | Self::ClassStmt { span, .. } => {
                *span
            }
            Self::ClassWhen(rule) => rule.span,
        }
    }
}

struct ElAttr {
    tag: Option<TagSpec>,
    attrs: Vec<AttrSpec>,
    doctype: Option<Span>,
    no_new: Option<Span>,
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
    let item_el = parse_item_el(&input.attrs)?;
    let extra_attrs = parse_bare_attr_list(&input.attrs)?;
    if !extra_attrs.is_empty() {
        return Err(err(
            extra_attrs[0].span(),
            "#[attr(...)] on a type is replaced in 0.5.0; place attributes inside #[el(tag, ...)]",
        ));
    }

    let tag = item_el.tag;
    let attrs = item_el.attrs;
    let doctype = item_el.doctype;
    let no_new = item_el.no_new.is_some();

    if let Some(dspan) = doctype
        && !tag.as_ref().is_some_and(TagSpec::is_html_root)
    {
        return Err(err(
            dspan,
            "`doctype` can only be used on `#[el(html, doctype, ...)]`",
        ));
    }
    if tag.is_none() && !attrs.is_empty() {
        return Err(err(attrs[0].span(), "attributes require a tag in #[el(tag, ...)]"));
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

    let mut new_impl = TokenStream::new();
    let (body, size_body) = match &input.data {
        Data::Struct(data) => {
            if !no_new {
                new_impl = synthesize_new(input, &data.fields)?;
            }
            let (pat, render, size_expr) =
                emit.fields(quote!(Self), &data.fields, tag.as_ref(), &attrs, false)?;
            if matches!(data.fields, Fields::Unit) {
                (render, size_expr)
            } else {
                (
                    quote!(let #pat = self; #render),
                    quote!(let #pat = self; #size_expr),
                )
            }
        }
        Data::Enum(data) => {
            if let Some(t) = &tag {
                validate_attrs_for_tag(t, &attrs)?;
            }
            if data.variants.is_empty() {
                (quote!(match *self {}), quote!(match *self {}))
            } else {
                let mut arms = Vec::with_capacity(data.variants.len());
                let mut size_arms = Vec::with_capacity(data.variants.len());
                for v in &data.variants {
                    let vident = &v.ident;
                    let vel = parse_item_el(&v.attrs)?;
                    if let Some(dspan) = vel.doctype {
                        return Err(err(dspan, "`doctype` cannot be used on enum variants"));
                    }
                    if let Some(nspan) = vel.no_new {
                        return Err(err(nspan, "`no_new` cannot be used on enum variants"));
                    }
                    let v_extra_attrs = parse_bare_attr_list(&v.attrs)?;
                    let path = quote!(Self::#vident);

                    let (pat, render, size_expr) = match (&tag, &vel.tag) {
                        (Some(outer), Some(inner)) => {
                            if !v_extra_attrs.is_empty() {
                                return Err(err(
                                    v_extra_attrs[0].span(),
                                    "place attributes inside #[el(tag, ...)]",
                                ));
                            }
                            if outer.is_void() {
                                return Err(err(
                                    inner.span(),
                                    "void element cannot wrap inner element",
                                ));
                            }
                            let when_path = matches!(v.fields, Fields::Named(_)).then_some(&path);
                            let (pat, inner_render, inner_size) =
                                emit.fields(path.clone(), &v.fields, Some(inner), &vel.attrs, true)?;
                            let outer_attrs = emit.attrs(outer, &attrs, when_path)?;
                            let child = quote!(#bluth::__private::InlineHtml(|__bluth_f: &mut ::core::fmt::Formatter<'_>| -> ::core::fmt::Result { #inner_render }));
                            let overhead = outer.size_overhead();
                            (
                                pat,
                                emit.tag(outer, outer_attrs, Some(child)),
                                quote!(#overhead + (#inner_size)),
                            )
                        }
                        (Some(outer), None) => {
                            let mut combined = attrs.clone();
                            combined.extend(vel.attrs);
                            combined.extend(v_extra_attrs);
                            emit.fields(path, &v.fields, Some(outer), &combined, true)?
                        }
                        (None, Some(inner)) => {
                            if !v_extra_attrs.is_empty() {
                                return Err(err(
                                    v_extra_attrs[0].span(),
                                    "place attributes inside #[el(tag, ...)]",
                                ));
                            }
                            emit.fields(path, &v.fields, Some(inner), &vel.attrs, true)?
                        }
                        (None, None) => {
                            if let Some(a) = v_extra_attrs.first() {
                                return Err(err(
                                    a.span(),
                                    "#[attr(...)] on a variant requires #[el(tag, ...)] on the enum or variant",
                                ));
                            }
                            emit.fields(path, &v.fields, None, &[], true)?
                        }
                    };
                    arms.push(quote!(#pat => { #render }));
                    size_arms.push(quote!(#pat => { #size_expr }));
                }
                (
                    quote!(match self { #(#arms)* }),
                    quote!(match self { #(#size_arms)* }),
                )
            }
        }
        Data::Union(u) => {
            return Err(err(
                u.union_token.span(),
                "Element cannot be derived for unions",
            ));
        }
    };

    let (body, size_body) = if doctype.is_some() {
        (
            quote! {
                __bluth_f.write_str("<!doctype html>")?;
                #body
            },
            quote!(15usize + { #size_body }),
        )
    } else {
        (body, size_body)
    };

    let name = &input.ident;
    let mut generics = input.generics.clone();
    if !emit.bounds.is_empty() {
        generics.make_where_clause().predicates.extend(emit.bounds);
    }
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let doc_response = if doctype.is_some() {
        quote! {
            #bluth::__impl_document_response!(
                impl_generics = [ #impl_generics ],
                name = #name,
                ty_generics = [ #ty_generics ],
                where_clause = [ #where_clause ],
            );
        }
    } else {
        quote!()
    };

    Ok(quote! {
        #new_impl

        impl #impl_generics #bluth::Html for #name #ty_generics #where_clause {
            fn write_html(&self, __bluth_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { #body }

            #[allow(unused_variables)]
            fn size_hint(&self) -> usize { #size_body }
        }

        impl #impl_generics ::core::fmt::Display for #name #ty_generics #where_clause {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #bluth::Html::write_html(self, f)
            }
        }

        #doc_response
    })
}

fn synthesize_new(input: &DeriveInput, fields: &Fields) -> syn::Result<TokenStream> {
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

    struct FieldDefault<'a> {
        ident: &'a Ident,
        ty: &'a Type,
        default_expr: Option<TokenStream>,
    }

    let mut entries = Vec::with_capacity(named.named.len());
    let mut has_any_default = false;

    for field in &named.named {
        let ident = field.ident.as_ref().unwrap();
        let default_expr = parse_default_attr(&field.attrs)?;
        let effective_default = match default_expr {
            Some(expr) => {
                has_any_default = true;
                Some(expr)
            }
            None if is_unit_type(&field.ty) => {
                has_any_default = true;
                Some(quote!(()))
            }
            None => None,
        };
        entries.push(FieldDefault {
            ident,
            ty: &field.ty,
            default_expr: effective_default,
        });
    }

    if !has_any_default {
        return Ok(TokenStream::new());
    }

    let required: Vec<&FieldDefault<'_>> = entries
        .iter()
        .filter(|e| e.default_expr.is_none())
        .collect();

    // Only specialize a generic when no required argument can infer it.
    let mut impl_params: Vec<GenericParam> = Vec::new();
    let mut ty_args: Vec<TokenStream> = Vec::new();
    let mut substituted = Vec::new();

    for param in &input.generics.params {
        match param {
            GenericParam::Type(tp) => {
                if let Some((_, default_ty)) = &tp.default
                    && {
                        let param = HashSet::from([&tp.ident]);
                        !required
                            .iter()
                            .any(|field| type_mentions_param(field.ty, &param))
                    }
                {
                    substituted.push((&tp.ident, default_ty));
                    ty_args.push(quote!(#default_ty));
                    continue;
                }
                let mut clean = tp.clone();
                clean.default = None;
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
                impl_params.push(GenericParam::Const(clean));
                let id = &cp.ident;
                ty_args.push(quote!(#id));
            }
        }
    }

    let name = &input.ident;
    let vis = &input.vis;
    let where_clause = &input.generics.where_clause;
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
    let initializer = |slot: Option<&Ident>| {
        let fields = entries.iter().map(|field| {
            let id = field.ident;
            match &field.default_expr {
                Some(expr) if slot != Some(id) => quote!(#id: #expr),
                _ => quote!(#id),
            }
        });
        quote!(Self { #(#fields),* })
    };
    let plain = initializer(None);

    // Struct update cannot change the type of a field: ..Button::new(label)
    // fixes A to (). For one optional generic slot, take its concrete value
    // after the usual required arguments, leaving all other defaults intact.
    let mut from = TokenStream::new();
    if let [(param, default)] = substituted.as_slice()
        && is_unit_type(default)
    {
        let params = HashSet::from([*param]);
        let mut uses = entries
            .iter()
            .filter(|e| type_mentions_param(e.ty, &params));
        if let (Some(slot), None) = (uses.next(), uses.next())
            && let Type::Path(path) = slot.ty
            && path.path.is_ident(*param)
        {
            let (generics, args, bounds) = input.generics.split_for_impl();
            let fields = required.iter().copied().chain([slot]);
            let names = fields.clone().map(|field| field.ident);
            let types: Vec<_> = fields.map(|field| field.ty).collect();
            let extended = initializer(Some(slot.ident));
            from = quote! {
                impl #generics ::core::convert::From<(#(#types,)*)> for #name #args #bounds {
                    fn from((#(#names,)*): (#(#types,)*)) -> Self {
                        #extended
                    }
                }
            };
        }
    }
    Ok(quote! {
        #from
        impl #impl_generics #name #ty_generics #where_clause {
            #[allow(dead_code)]
            #vis fn new(#(#req_args),*) -> Self {
                #plain
            }
        }
    })
}

fn parse_default_attr(attrs: &[Attribute]) -> syn::Result<Option<TokenStream>> {
    let mut found = None;
    for a in attrs.iter().filter(|a| a.path().is_ident("default")) {
        if found.is_some() {
            return Err(err(a.span(), "duplicate #[default(...)] attribute"));
        }
        match &a.meta {
            Meta::Path(_) => found = Some(quote!(::core::default::Default::default())),
            Meta::List(_) => {
                let expr: Expr = a.parse_args()?;
                found = Some(quote!(#expr));
            }
            Meta::NameValue(_) => {
                return Err(err(a.span(), "expected #[default] or #[default(expr)]"));
            }
        }
    }
    Ok(found)
}

fn is_unit_type(ty: &Type) -> bool {
    matches!(ty, Type::Tuple(t) if t.elems.is_empty())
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
        is_enum_variant: bool,
    ) -> syn::Result<(TokenStream, TokenStream, TokenStream)> {
        if tag.is_none() && !base_attrs.is_empty() {
            return Err(err(
                base_attrs[0].span(),
                "attributes require a tag in #[el(tag, ...)]",
            ));
        }
        let bluth = self.bluth;
        let is_tuple = matches!(fields, Fields::Unnamed(_));
        let mut pat_items = Vec::new();
        let mut attr_specs = base_attrs.to_vec();
        let mut children = Vec::new();
        let mut child_sizes: Vec<TokenStream> = Vec::new();

        for (idx, field) in fields.iter().enumerate() {
            if is_enum_variant
                && let Some(da) = field.attrs.iter().find(|a| a.path().is_ident("default"))
            {
                return Err(err(
                    da.span(),
                    "#[default(...)] is only supported on named struct fields",
                ));
            }

            let mut bare_el: Option<&Attribute> = None;
            let mut stacked_els: Vec<(TagSpec, Vec<AttrSpec>)> = Vec::new();
            let mut field_attrs: Vec<&Attribute> = Vec::new();
            let mut data_attr: Option<&Attribute> = None;

            for a in &field.attrs {
                if a.path().is_ident("el") {
                    match &a.meta {
                        Meta::Path(_) => {
                            if bare_el.is_some() || !stacked_els.is_empty() {
                                return Err(err(a.span(), "duplicate #[el] attribute"));
                            }
                            bare_el = Some(a);
                        }
                        Meta::List(_) => {
                            if bare_el.is_some() {
                                return Err(err(
                                    a.span(),
                                    "cannot combine bare #[el] with #[el(tag, ...)]",
                                ));
                            }
                            let parsed = a.parse_args_with(parse_el_args)?;
                            if let Some(dspan) = parsed.doctype {
                                return Err(err(dspan, "`doctype` can only be used on a struct"));
                            }
                            if let Some(nspan) = parsed.no_new {
                                return Err(err(nspan, "`no_new` can only be used on a struct"));
                            }
                            let Some(ftag) = parsed.tag else {
                                return Err(err(a.span(), "expected #[el] or #[el(tag, ...)]"));
                            };
                            stacked_els.push((ftag, parsed.attrs));
                        }
                        Meta::NameValue(_) => {
                            return Err(err(a.span(), "expected #[el] or #[el(tag, ...)]"));
                        }
                    }
                } else if a.path().is_ident("attr") {
                    field_attrs.push(a);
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

            let bool_class = parse_bool_class_attrs(&field.attrs)?;
            let bind = format_ident!("__bluth_f{idx}");
            match &field.ident {
                Some(fname) if data_attr.is_some() => pat_items.push(quote!(#fname)),
                Some(fname) => pat_items.push(quote!(#fname: #bind)),
                None => pat_items.push(quote!(#bind)),
            }

            let when_path = matches!(fields, Fields::Named(_)).then_some(&path);

            if let Some(a) = data_attr {
                if is_tuple {
                    return Err(err(a.span(), "#[data] cannot be used on tuple fields"));
                }
                if bare_el.is_some()
                    || !stacked_els.is_empty()
                    || !field_attrs.is_empty()
                    || bool_class.is_some()
                {
                    return Err(err(
                        a.span(),
                        "#[data] cannot be combined with #[el], #[attr], or #[class]",
                    ));
                }
            } else if bare_el.is_some()
                || !stacked_els.is_empty()
                || (is_tuple && field_attrs.is_empty() && bool_class.is_none())
            {
                if tag.is_some_and(TagSpec::is_void) {
                    return Err(err(field.span(), "void element cannot have children"));
                }
                if !field_attrs.is_empty() {
                    return Err(err(
                        field_attrs[0].span(),
                        "place wrapper attributes inside #[el(tag, ...)] instead of a separate #[attr(...)]",
                    ));
                }
                if let Some(bc) = bool_class {
                    return Err(err(bc.span, "#[class(...)] cannot be combined with #[el]"));
                }
                if stacked_els.is_empty() {
                    self.push_bound(&field.ty, quote!(#bluth::Html));
                    children.push(quote!(#bluth::Html::write_html(#bind, __bluth_f)?;));
                    child_sizes.push(quote!(#bluth::Html::size_hint(#bind)));
                } else {
                    // Validate: only the innermost layer may be void.
                    for (layer_idx, (ltag, _)) in stacked_els.iter().enumerate() {
                        if layer_idx + 1 < stacked_els.len() && ltag.is_void() {
                            return Err(err(
                                ltag.span(),
                                "void element cannot wrap inner elements",
                            ));
                        }
                    }

                    // Build from innermost outward.
                    let (innermost_tag, innermost_attrs) = stacked_els.last().unwrap();
                    let innermost_attr_tokens =
                        self.attrs(innermost_tag, innermost_attrs, when_path)?;
                    let (mut current_render, mut current_size) = if innermost_tag.is_void() {
                        let call = self.tag(innermost_tag, innermost_attr_tokens, None);
                        let ov = innermost_tag.size_overhead();
                        (
                            quote!(#bluth::__private::assert_unit(#bind); #call),
                            quote!(#ov),
                        )
                    } else {
                        self.push_bound(&field.ty, quote!(#bluth::Html));
                        let call =
                            self.tag(innermost_tag, innermost_attr_tokens, Some(quote!(#bind)));
                        let ov = innermost_tag.size_overhead();
                        (call, quote!(#ov + #bluth::Html::size_hint(#bind)))
                    };

                    for (outer_tag, outer_attrs) in stacked_els[..stacked_els.len() - 1].iter().rev()
                    {
                        let oa = self.attrs(outer_tag, outer_attrs, when_path)?;
                        let wrapped = quote!(#bluth::__private::InlineHtml(|__bluth_f: &mut ::core::fmt::Formatter<'_>| -> ::core::fmt::Result { #current_render }));
                        current_render = self.tag(outer_tag, oa, Some(wrapped));
                        let ov = outer_tag.size_overhead();
                        current_size = quote!(#ov + (#current_size));
                    }

                    children.push(quote!(#current_render?;));
                    child_sizes.push(current_size);
                }
            } else if let Some(first) = field_attrs.first() {
                let Some(enclosing_tag) = tag else {
                    return Err(err(first.span(), "#[attr] field requires #[el(tag, ...)]"));
                };
                if field_attrs.len() > 1 {
                    return Err(err(
                        field_attrs[1].span(),
                        "duplicate #[attr] role on field",
                    ));
                }
                match &first.meta {
                    Meta::Path(_) => {
                        if let Some(bc) = bool_class {
                            return Err(err(
                                bc.span,
                                "#[class(true = ..., false = ...)] can only be paired with a boolean #[attr(...)] or used standalone on a bool field",
                            ));
                        }
                        self.push_bound(&field.ty, quote!(#bluth::Attrs));
                        attr_specs.push(AttrSpec::Expr {
                            expr: quote!(#bind),
                            span: field.span(),
                        });
                    }
                    Meta::List(_) => {
                        let (key, kind, name_span) =
                            first.parse_args_with(|input: ParseStream<'_>| {
                                parse_field_named_attr(input, enclosing_tag)
                            })?;
                        if let Some(bc) = &bool_class
                            && !matches!(kind, AttrKind::Bool(_))
                        {
                            return Err(err(
                                bc.span,
                                "#[class(true = ..., false = ...)] can only be paired with a boolean #[attr(...)] or used standalone on a bool field",
                            ));
                        }
                        match &kind {
                            AttrKind::Class => {
                                self.push_bound(&field.ty, quote!(#bluth::attr::ClassTokens));
                            }
                            AttrKind::Bool(_) => {
                                self.push_bound(&field.ty, quote!(#bluth::attr::BoolAttrValue));
                            }
                            AttrKind::Signals => {
                                self.push_bound(&field.ty, quote!(#bluth::Signals));
                            }
                            _ => {
                                self.push_bound(&field.ty, quote!(#bluth::attr::AttrValue));
                            }
                        }
                        attr_specs.push(AttrSpec::Named {
                            key,
                            kind,
                            expr: quote!(#bind),
                            lit_str: None,
                            span: name_span,
                        });
                        if let Some(bc) = bool_class {
                            let stmt = emit_bool_class(&quote!(#bind), &bc, bluth);
                            attr_specs.push(AttrSpec::ClassStmt {
                                stmt,
                                span: bc.span,
                            });
                        }
                    }
                    Meta::NameValue(_) => {
                        return Err(err(
                            first.span(),
                            "expected #[attr], #[attr(name)], or #[attr(signals)]",
                        ));
                    }
                }
            } else if let Some(bc) = bool_class {
                if tag.is_none() {
                    return Err(err(
                        bc.span,
                        "#[class(...)] on a field requires #[el(tag, ...)]",
                    ));
                }
                let stmt = emit_bool_class(&quote!(#bind), &bc, bluth);
                attr_specs.push(AttrSpec::ClassStmt {
                    stmt,
                    span: bc.span,
                });
            } else {
                return Err(err(
                    field.span(),
                    "field must declare a role: #[el], #[el(tag, ...)], #[attr], #[attr(name)], #[attr(signals)], #[class(...)], or #[data]",
                ));
            }
        }

        let when_path = matches!(fields, Fields::Named(_)).then_some(&path);
        let pat = match fields {
            Fields::Named(_) => quote!(#path { #(#pat_items),* }),
            Fields::Unnamed(_) => quote!(#path(#(#pat_items),*)),
            Fields::Unit => path.clone(),
        };
        let total_children_size = if child_sizes.is_empty() {
            quote!(0usize)
        } else {
            quote!(0usize #(+ (#child_sizes))*)
        };

        let (render, size_expr) = match tag {
            None => (
                quote!(#(#children)* ::core::result::Result::Ok(())),
                total_children_size,
            ),
            Some(tag) => {
                let attrs_expr = self.attrs(tag, &attr_specs, when_path)?;
                let ov = tag.size_overhead();
                if tag.is_void() {
                    (self.tag(tag, attrs_expr, None), quote!(#ov))
                } else {
                    let kids = if children.is_empty() {
                        quote!(())
                    } else {
                        quote!(#bluth::__private::InlineHtml(|__bluth_f: &mut ::core::fmt::Formatter<'_>| -> ::core::fmt::Result { #(#children)* ::core::result::Result::Ok(()) }))
                    };
                    (
                        self.tag(tag, attrs_expr, Some(kids)),
                        quote!(#ov + (#total_children_size)),
                    )
                }
            }
        };
        Ok((pat, render, size_expr))
    }

    fn tag(&self, tag: &TagSpec, attrs: TokenStream, kids: Option<TokenStream>) -> TokenStream {
        let bluth = self.bluth;
        let el = match (tag, kids) {
            (
                TagSpec::Html {
                    fn_name,
                    is_void: true,
                    span,
                    ..
                },
                None,
            ) => {
                let ident = Ident::new(fn_name, *span);
                quote!(#bluth::el::#ident(#attrs))
            }
            (
                TagSpec::Html {
                    fn_name,
                    is_void: false,
                    span,
                    ..
                },
                Some(c),
            ) => {
                let ident = Ident::new(fn_name, *span);
                quote!(#bluth::el::#ident(#attrs, #c))
            }
            (TagSpec::Custom { name, .. }, Some(c)) => quote!(#bluth::el::el(#name, #attrs, #c)),
            _ => unreachable!(),
        };
        quote!(#bluth::Html::write_html(&#el, __bluth_f))
    }

    fn attrs(
        &self,
        tag: &TagSpec,
        specs: &[AttrSpec],
        self_path: Option<&TokenStream>,
    ) -> syn::Result<TokenStream> {
        validate_attrs_for_tag(tag, specs)?;

        let bluth = self.bluth;
        let mut seen = HashSet::new();
        let mut classes = Vec::new();
        let mut compound_classes = Vec::new();
        let mut first_class = None;

        for (idx, spec) in specs.iter().enumerate() {
            match spec {
                AttrSpec::Named {
                    key,
                    kind,
                    expr,
                    span,
                    ..
                } => {
                    if matches!(kind, AttrKind::Class) {
                        first_class.get_or_insert(idx);
                        classes.push(quote!(
                            let __bluth_c = #expr;
                            #bluth::attr::ClassTokens::write_class_tokens(&__bluth_c, __bluth_list)?;
                        ));
                    } else if !seen.insert(key.as_str()) {
                        return Err(err(
                            *span,
                            format!("duplicate attribute `{key}` on element"),
                        ));
                    }
                }
                AttrSpec::ClassStmt { stmt, .. } => {
                    first_class.get_or_insert(idx);
                    classes.push(stmt.clone());
                }
                AttrSpec::ClassWhen(rule) => {
                    let Some(path) = self_path else {
                        return Err(err(
                            rule.span,
                            "`when(...)` requires a struct or enum variant with named fields",
                        ));
                    };
                    first_class.get_or_insert(idx);
                    compound_classes.push(emit_when_rule(path, rule, bluth));
                }
                AttrSpec::Expr { .. } => {}
            }
        }
        if specs.is_empty() {
            return Ok(quote!(()));
        }

        let mut stmts = Vec::new();
        for (idx, spec) in specs.iter().enumerate() {
            if first_class == Some(idx) {
                stmts.push(quote!(
                    #bluth::Attrs::write_attrs(
                        &#bluth::attr::classes(#bluth::__private::InlineClassTokens(
                            |__bluth_list: &mut #bluth::attr::ClassList<'_, '_>| -> ::core::fmt::Result {
                                #(#classes)*
                                #(#compound_classes)*
                                ::core::result::Result::Ok(())
                            }
                        )),
                        __bluth_f
                    )?;
                ));
                continue;
            }
            match spec {
                AttrSpec::Named {
                    kind: AttrKind::Class,
                    ..
                }
                | AttrSpec::ClassStmt { .. }
                | AttrSpec::ClassWhen(_) => {}
                AttrSpec::Expr { expr, .. } => {
                    stmts.push(quote!(
                        let __bluth_a = #expr;
                        #bluth::Attrs::write_attrs(&__bluth_a, __bluth_f)?;
                    ));
                }
                AttrSpec::Named {
                    kind, expr, span, ..
                } => {
                    let stmt = match kind {
                        AttrKind::Value(f) | AttrKind::Bool(f) => {
                            let id = Ident::new(f, *span);
                            quote!(#bluth::Attrs::write_attrs(&#bluth::attr::#id(#expr), __bluth_f)?;)
                        }
                        AttrKind::Aria(s) => {
                            quote!(#bluth::Attrs::write_attrs(&#bluth::attr::aria(#s, #expr), __bluth_f)?;)
                        }
                        AttrKind::Data(s) => {
                            quote!(#bluth::Attrs::write_attrs(&#bluth::attr::data(#s, #expr), __bluth_f)?;)
                        }
                        AttrKind::Signals => {
                            quote!(
                                let __bluth_sig = #expr;
                                #bluth::Attrs::write_attrs(
                                    &#bluth::attr::custom(
                                        "data-signals",
                                        ::core::fmt::from_fn(|__bluth_sf| {
                                            use #bluth::Signals as _;
                                            __bluth_sig.write_signals_json(__bluth_sf)
                                        })
                                    ),
                                    __bluth_f
                                )?;
                            )
                        }
                        AttrKind::Class => unreachable!(),
                    };
                    stmts.push(stmt);
                }
            }
        }
        Ok(quote!(
            #bluth::__private::InlineAttrs(
                |__bluth_f: &mut ::core::fmt::Formatter<'_>| -> ::core::fmt::Result {
                    #(#stmts)*
                    ::core::result::Result::Ok(())
                }
            )
        ))
    }
}

fn validate_attrs_for_tag(tag: &TagSpec, specs: &[AttrSpec]) -> syn::Result<()> {
    for spec in specs {
        if let AttrSpec::Named {
            key,
            kind,
            lit_str,
            span,
            ..
        } = spec
        {
            if matches!(kind, AttrKind::Value(_) | AttrKind::Bool(_))
                && !attr_allowed_on_tag(tag, key)
            {
                return Err(err(
                    *span,
                    format!(
                        "attribute `{key}` is not valid on `<{}>`; use a valid attribute for this tag or `bluth::attr::custom(...)`",
                        tag.tag_name()
                    ),
                ));
            }
            if let Some((val, lspan)) = lit_str {
                validate_literal_value(tag.tag_name(), key, val, *lspan)?;
            }
        }
    }
    Ok(())
}

fn validate_literal_value(tag: &str, attr: &str, val: &str, span: Span) -> syn::Result<()> {
    match (tag, attr) {
        ("button", "type") if !matches!(val, "submit" | "reset" | "button") => Err(err(
            span,
            format!("invalid `<button type=\"{val}\">`; expected `submit`, `reset`, or `button`"),
        )),
        ("input", "type") if !INPUT_TYPES.contains(&val) => Err(err(
            span,
            format!("invalid `<input type=\"{val}\">`; expected a standard HTML5 input type"),
        )),
        ("form", "method")
            if !matches!(val.to_ascii_lowercase().as_str(), "get" | "post" | "dialog") =>
        {
            Err(err(
                span,
                format!("invalid `<form method=\"{val}\">`; expected `get`, `post`, or `dialog`"),
            ))
        }
        ("img" | "iframe", "loading") if !matches!(val, "eager" | "lazy") => Err(err(
            span,
            format!("invalid `loading=\"{val}\"` on `<{tag}>`; expected `eager` or `lazy`"),
        )),
        ("a" | "form" | "area" | "base", "target")
            if val.starts_with('_') && !matches!(val, "_self" | "_blank" | "_parent" | "_top") =>
        {
            Err(err(
                span,
                format!(
                    "invalid `target=\"{val}\"` on `<{tag}>`; keyword targets must be `_self`, `_blank`, `_parent`, or `_top`"
                ),
            ))
        }
        _ => Ok(()),
    }
}

fn attr_allowed_on_tag(tag: &TagSpec, attr: &str) -> bool {
    match tag {
        TagSpec::Custom { .. } => true,
        TagSpec::Html { is_svg: true, .. } => {
            GLOBAL_VALUE_ATTRS.contains(&attr)
                || GLOBAL_BOOL_ATTRS.contains(&attr)
                || SVG_ATTRS.contains(&attr)
        }
        TagSpec::Html { tag, .. } => {
            if GLOBAL_VALUE_ATTRS.contains(&attr) || GLOBAL_BOOL_ATTRS.contains(&attr) {
                return true;
            }
            match attr {
                "href" => matches!(tag.as_str(), "a" | "area" | "base" | "link"),
                "src" => matches!(
                    tag.as_str(),
                    "audio" | "embed" | "iframe" | "img" | "input" | "script" | "source" | "track" | "video"
                ),
                "alt" => matches!(tag.as_str(), "area" | "img" | "input"),
                "charset" => tag == "meta",
                "content" | "http-equiv" | "property" => tag == "meta",
                "rel" => matches!(tag.as_str(), "a" | "area" | "form" | "link"),
                "as" => tag == "link",
                "media" => matches!(tag.as_str(), "link" | "source" | "style"),
                "sizes" => matches!(tag.as_str(), "img" | "link" | "source"),
                "srcset" => matches!(tag.as_str(), "img" | "source"),
                "integrity" => matches!(tag.as_str(), "link" | "script"),
                "crossorigin" => matches!(tag.as_str(), "audio" | "img" | "link" | "script" | "video"),
                "referrerpolicy" => matches!(
                    tag.as_str(),
                    "a" | "area" | "iframe" | "img" | "link" | "script"
                ),
                "async" | "defer" | "nomodule" => tag == "script",
                "type" => matches!(
                    tag.as_str(),
                    "a" | "button" | "embed" | "input" | "link" | "ol" | "script" | "source" | "style"
                ),
                "target" => matches!(tag.as_str(), "a" | "area" | "base" | "form"),
                "download" => matches!(tag.as_str(), "a" | "area"),
                "action" | "method" | "enctype" | "novalidate" | "accept-charset" => tag == "form",
                "name" => matches!(
                    tag.as_str(),
                    "button"
                        | "fieldset"
                        | "form"
                        | "iframe"
                        | "input"
                        | "map"
                        | "meta"
                        | "output"
                        | "select"
                        | "slot"
                        | "textarea"
                        | "details"
                ),
                "value" => matches!(
                    tag.as_str(),
                    "button" | "input" | "li" | "meter" | "option" | "progress"
                ),
                "placeholder" => matches!(tag.as_str(), "input" | "textarea"),
                "disabled" => matches!(
                    tag.as_str(),
                    "button" | "fieldset" | "input" | "optgroup" | "option" | "select" | "textarea"
                ),
                "checked" | "accept" | "pattern" | "step" | "size" => tag == "input",
                "selected" => tag == "option",
                "required" => matches!(tag.as_str(), "input" | "select" | "textarea"),
                "readonly" => matches!(tag.as_str(), "input" | "textarea"),
                "multiple" => matches!(tag.as_str(), "input" | "select"),
                "autocomplete" => matches!(tag.as_str(), "form" | "input" | "select" | "textarea"),
                "maxlength" | "minlength" => matches!(tag.as_str(), "input" | "textarea"),
                "min" | "max" => matches!(tag.as_str(), "input" | "meter" | "progress"),
                "rows" | "cols" | "wrap" => tag == "textarea",
                "for" => matches!(tag.as_str(), "label" | "output"),
                "form" => matches!(
                    tag.as_str(),
                    "button" | "fieldset" | "input" | "meter" | "output" | "select" | "textarea"
                ),
                "formnovalidate" => matches!(tag.as_str(), "button" | "input"),
                "popovertarget" => matches!(tag.as_str(), "button" | "input"),
                "open" => matches!(tag.as_str(), "details" | "dialog"),
                "colspan" | "rowspan" => matches!(tag.as_str(), "td" | "th"),
                "scope" => tag == "th",
                "start" | "reversed" => tag == "ol",
                "datetime" => matches!(tag.as_str(), "time" | "del" | "ins"),
                "width" | "height" => matches!(
                    tag.as_str(),
                    "canvas" | "embed" | "iframe" | "img" | "input" | "source" | "video"
                ),
                "loading" => matches!(tag.as_str(), "iframe" | "img"),
                "allowfullscreen" => tag == "iframe",
                "autoplay" | "controls" | "loop" | "muted" => matches!(tag.as_str(), "audio" | "video"),
                "playsinline" => tag == "video",
                "default" => tag == "track",
                "ismap" => tag == "img",
                _ => false,
            }
        }
    }
}

fn parse_item_el(attrs: &[Attribute]) -> syn::Result<ElAttr> {
    let mut found: Option<ElAttr> = None;
    for a in attrs.iter().filter(|a| a.path().is_ident("el")) {
        if found.is_some() {
            return Err(err(
                a.span(),
                "duplicate #[el(...)] attribute on item (stacking is only supported on fields)",
            ));
        }
        if !matches!(a.meta, Meta::List(_)) {
            return Err(err(
                a.span(),
                "expected #[el(tag, ...)] or #[el(no_new)]",
            ));
        }
        found = Some(a.parse_args_with(parse_el_args)?);
    }
    Ok(found.unwrap_or(ElAttr {
        tag: None,
        attrs: Vec::new(),
        doctype: None,
        no_new: None,
    }))
}

fn parse_el_args(input: ParseStream<'_>) -> syn::Result<ElAttr> {
    if input.is_empty() {
        return Err(err(input.span(), "#[el(...)] cannot be empty"));
    }

    let mut tag = None;
    let mut doctype = None;
    let mut no_new = None;
    let mut attrs = Vec::new();

    // First item may be `no_new` (for fragment structs) or a tag spec.
    let fork = input.fork();
    if let Ok(id) = Ident::parse_any(&fork)
        && id == "no_new"
        && (fork.is_empty() || fork.peek(Token![,]))
    {
        let id = Ident::parse_any(input)?;
        no_new = Some(id.span());
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
        if !input.is_empty() {
            return Err(err(input.span(), "unexpected tokens after `no_new`"));
        }
        return Ok(ElAttr {
            tag,
            attrs,
            doctype,
            no_new,
        });
    }

    tag = Some(parse_tag_spec(input)?);

    while input.peek(Token![,]) {
        input.parse::<Token![,]>()?;
        if input.is_empty() {
            break;
        }
        // Check for item flags `doctype` or `no_new` (bare identifiers not followed by `=`).
        let flag_fork = input.fork();
        if let Ok(id) = Ident::parse_any(&flag_fork)
            && (flag_fork.is_empty() || flag_fork.peek(Token![,]))
        {
            if id == "doctype" {
                let id = Ident::parse_any(input)?;
                if doctype.is_some() {
                    return Err(err(id.span(), "duplicate `doctype` flag"));
                }
                doctype = Some(id.span());
                continue;
            }
            if id == "no_new" {
                let id = Ident::parse_any(input)?;
                if no_new.is_some() {
                    return Err(err(id.span(), "duplicate `no_new` flag"));
                }
                no_new = Some(id.span());
                continue;
            }
        }
        attrs.push(parse_one_attr(input)?);
    }

    if !input.is_empty() {
        return Err(err(input.span(), "expected `,` between items in #[el(...)]"));
    }

    Ok(ElAttr {
        tag,
        attrs,
        doctype,
        no_new,
    })
}

fn parse_tag_spec(input: ParseStream<'_>) -> syn::Result<TagSpec> {
    let ident = Ident::parse_any(input)?;
    let span = ident.span();
    let name = ident.to_string();

    if name == "custom" && input.peek(Token![=]) {
        input.parse::<Token![=]>()?;
        let lit: LitStr = input.parse()?;
        let custom_name = lit.value();
        let valid = !custom_name.is_empty()
            && custom_name.as_bytes()[0].is_ascii_lowercase()
            && custom_name.contains('-')
            && custom_name.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
            });
        return valid
            .then(|| TagSpec::Custom {
                name: custom_name,
                span: lit.span(),
            })
            .ok_or_else(|| err(lit.span(), "invalid custom element name (must be lowercase and contain `-`)"));
    }

    if VOID_TAGS.contains(&name.as_str()) {
        let fn_name = VOID_TAGS.iter().copied().find(|&t| t == name).unwrap();
        return Ok(TagSpec::Html {
            tag: name,
            fn_name,
            is_void: true,
            is_svg: false,
            span,
        });
    }
    if HTML_TAGS.contains(&name.as_str()) {
        let fn_name = HTML_TAGS.iter().copied().find(|&t| t == name).unwrap();
        return Ok(TagSpec::Html {
            tag: name,
            fn_name,
            is_void: false,
            is_svg: false,
            span,
        });
    }
    if let Some(fn_name) = svg_tag_fn(&name) {
        return Ok(TagSpec::Html {
            tag: name,
            fn_name,
            is_void: false,
            is_svg: true,
            span,
        });
    }

    Err(err(
        span,
        format!(
            "unknown HTML/SVG element `{name}`; use a standard HTML5/SVG tag or `custom = \"my-el\"`"
        ),
    ))
}

fn svg_tag_fn(name: &str) -> Option<&'static str> {
    match name {
        "use" => Some("use_"),
        "clipPath" => Some("clip_path"),
        "linearGradient" => Some("linear_gradient"),
        "radialGradient" => Some("radial_gradient"),
        _ => SVG_TAGS.iter().copied().find(|&t| t == name),
    }
}

fn parse_bare_attr_list(attrs: &[Attribute]) -> syn::Result<Vec<AttrSpec>> {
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
    if peek_when_rule(input) {
        return Ok(AttrSpec::ClassWhen(parse_when_rule(input)?));
    }
    let fork = input.fork();
    if let Ok((key, span)) = parse_attr_name(&fork) {
        if fork.peek(Token![?]) {
            let q: Token![?] = fork.parse()?;
            return Err(err(
                q.span(),
                "`name?` syntax was removed in 0.5.0; `Option<T>` values work directly with `name = ...`",
            ));
        }
        if fork.peek(Token![=]) && !fork.peek(Token![==]) {
            fork.parse::<Token![=]>()?;
            input.advance_to(&fork);
            let expr: Expr = input.parse()?;
            let lit_str = match &expr {
                Expr::Lit(el) => match &el.lit {
                    Lit::Str(s) => Some((s.value(), s.span())),
                    _ => None,
                },
                _ => None,
            };
            let kind = classify_attr(&key, span)?;
            return Ok(AttrSpec::Named {
                key,
                kind,
                expr: quote!(#expr),
                lit_str,
                span,
            });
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
    Ok(AttrSpec::Expr {
        expr: quote!(#expr),
        span,
    })
}

fn parse_field_named_attr(
    input: ParseStream<'_>,
    enclosing_tag: &TagSpec,
) -> syn::Result<(String, AttrKind, Span)> {
    let (key, span) = parse_attr_name(input)?;
    if input.peek(Token![?]) {
        let q: Token![?] = input.parse()?;
        return Err(err(
            q.span(),
            "`#[attr(name?)]` was removed in 0.5.0; `Option<T>` fields work directly with `#[attr(name)]`",
        ));
    }
    if !input.is_empty() {
        return Err(err(
            input.span(),
            "expected #[attr(name)] or #[attr(signals)]",
        ));
    }
    let kind = classify_attr(&key, span)?;
    if matches!(kind, AttrKind::Value(_) | AttrKind::Bool(_))
        && !attr_allowed_on_tag(enclosing_tag, &key)
    {
        return Err(err(
            span,
            format!(
                "attribute `{key}` is not valid on `<{}>`; use a valid attribute for this tag or `bluth::attr::custom(...)`",
                enclosing_tag.tag_name()
            ),
        ));
    }
    Ok((key, kind, span))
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

fn classify_attr(name: &str, span: Span) -> syn::Result<AttrKind> {
    if name == "class" {
        return Ok(AttrKind::Class);
    }
    if name == "signals" {
        return Ok(AttrKind::Signals);
    }
    if let Some(f) = bool_attr_fn(name) {
        return Ok(AttrKind::Bool(f));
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
            "unknown HTML/SVG attribute `{name}`; use a standard HTML5/SVG attribute, `aria-*`, `data-*`, `signals`, or `bluth::attr::custom(...)`"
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
        "viewBox" => Some("view_box"),
        "preserveAspectRatio" => Some("preserve_aspect_ratio"),
        "stroke-width" => Some("stroke_width"),
        "stroke-linecap" => Some("stroke_linecap"),
        "stroke-linejoin" => Some("stroke_linejoin"),
        "stop-color" => Some("stop_color"),
        "stop-opacity" => Some("stop_opacity"),
        "clip-path" => Some("clip_path"),
        "fill-rule" => Some("fill_rule"),
        "clip-rule" => Some("clip_rule"),
        _ => ALL_VALUE_ATTRS.iter().copied().find(|&a| a == name),
    }
}

fn bool_attr_fn(name: &str) -> Option<&'static str> {
    match name {
        "async" => Some("async_"),
        "loop" => Some("loop_"),
        _ => ALL_BOOL_ATTRS.iter().copied().find(|&a| a == name),
    }
}

fn datastar_replacement(name: &str) -> Option<&'static str> {
    DATASTAR_EXACT
        .iter()
        .find(|(k, _)| *k == name)
        .or_else(|| DATASTAR_PREFIX.iter().find(|(k, _)| name.starts_with(*k)))
        .map(|(_, v)| *v)
}

fn type_mentions_param(ty: &Type, params: &HashSet<&Ident>) -> bool {
    match ty {
        Type::Path(tp) => {
            tp.qself
                .as_ref()
                .is_some_and(|q| type_mentions_param(&q.ty, params))
                || (tp.qself.is_none()
                    && tp.path.leading_colon.is_none()
                    && tp
                        .path
                        .segments
                        .first()
                        .is_some_and(|s| params.contains(&s.ident)))
                || tp.path.segments.iter().any(|s| match &s.arguments {
                    PathArguments::AngleBracketed(ab) => ab.args.iter().any(|a| match a {
                        GenericArgument::Type(t) => type_mentions_param(t, params),
                        GenericArgument::AssocType(a) => type_mentions_param(&a.ty, params),
                        _ => false,
                    }),
                    PathArguments::Parenthesized(p) => {
                        p.inputs.iter().any(|arg| type_mentions_param(&arg.ty, params))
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
