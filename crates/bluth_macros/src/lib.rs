mod class_tokens;
mod element;
mod route;

use heck::{ToLowerCamelCase, ToShoutySnakeCase};
use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use quote::quote;
use syn::{Data, DeriveInput, Fields, Ident, Type, Visibility, parse_macro_input};

fn bluth_crate() -> proc_macro2::TokenStream {
    match crate_name("bluth") {
        Ok(FoundCrate::Itself) => quote!(::bluth),
        Ok(FoundCrate::Name(name)) => {
            let ident = Ident::new(&name, proc_macro2::Span::call_site());
            quote!(::#ident)
        }
        Err(_) => quote!(::bluth),
    }
}

#[proc_macro_derive(Element, attributes(el, attr, class, data, default))]
pub fn derive_element(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match element::derive_element_impl(&input, &bluth_crate()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[proc_macro_derive(ClassTokens, attributes(class, data, default))]
pub fn derive_class_tokens(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match class_tokens::derive_class_tokens_impl(&input, &bluth_crate()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[proc_macro_derive(Route, attributes(route, query))]
pub fn derive_route(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match route::derive_route_impl(&input, &bluth_crate()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[proc_macro_derive(Signals, attributes(signal))]
pub fn derive_signals(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    match derive_signals_impl(&input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

struct SignalField {
    vis: Visibility,
    ident: Ident,
    const_ident: Ident,
    wire_name: String,
    ty: Type,
}

fn parse_signal_name(field: &syn::Field, ident: &Ident) -> syn::Result<String> {
    let mut custom_name: Option<String> = None;

    for attr in &field.attrs {
        if !attr.path().is_ident("signal") {
            continue;
        }
        if custom_name.is_some() {
            return Err(syn::Error::new_spanned(
                attr,
                "duplicate #[signal(...)] attribute on field",
            ));
        }
        let parsed = attr.parse_args_with(|input: syn::parse::ParseStream| {
            let key: Ident = input.parse()?;
            if key != "name" {
                return Err(syn::Error::new_spanned(key, "expected `name = \"...\"`"));
            }
            input.parse::<syn::Token![=]>()?;
            let lit: syn::LitStr = input.parse()?;
            if !input.is_empty() {
                return Err(syn::Error::new(
                    input.span(),
                    "unexpected tokens after signal name",
                ));
            }
            Ok(lit.value())
        })?;
        custom_name = Some(parsed);
    }

    Ok(custom_name.unwrap_or_else(|| ident.to_string().to_lower_camel_case()))
}

fn parse_fields(input: &DeriveInput) -> syn::Result<Vec<SignalField>> {
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Signals can only be derived for structs with named fields",
        ));
    };

    let Fields::Named(named) = &data.fields else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Signals can only be derived for structs with named fields",
        ));
    };

    named
        .named
        .iter()
        .map(|field| {
            let ident = field
                .ident
                .clone()
                .ok_or_else(|| syn::Error::new_spanned(field, "expected named field"))?;
            let const_name = ident.to_string().to_shouty_snake_case();
            let const_ident = Ident::new(&const_name, ident.span());
            let wire_name = parse_signal_name(field, &ident)?;
            Ok(SignalField {
                vis: field.vis.clone(),
                ident,
                const_ident,
                wire_name,
                ty: field.ty.clone(),
            })
        })
        .collect()
}

fn is_option_type(ty: &Type) -> bool {
    let Type::Path(type_path) = ty else {
        return false;
    };
    type_path.qself.is_none()
        && type_path
            .path
            .segments
            .last()
            .is_some_and(|seg| seg.ident == "Option")
}

fn derive_signals_impl(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let bluth = bluth_crate();
    let fields = parse_fields(input)?;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let key_consts = fields.iter().map(|field| {
        let vis = &field.vis;
        let const_ident = &field.const_ident;
        let ty = &field.ty;
        let wire_name = &field.wire_name;
        quote! {
            #[allow(dead_code)]
            #vis const #const_ident: #bluth::SignalKey<#ty> = #bluth::SignalKey::new(#wire_name);
        }
    });

    let stream_entries = fields.iter().enumerate().map(|(idx, field)| {
        let ident = &field.ident;
        let wire_name = &field.wire_name;
        let comma = if idx > 0 {
            quote!(f.write_str(",")?;)
        } else {
            quote!()
        };
        quote! {
            #comma
            #bluth::signal::write_json_value(#wire_name, f)?;
            f.write_str(":")?;
            #bluth::signal::write_json_value(&self.#ident, f)?;
        }
    });

    let serialize_entries = fields.iter().map(|field| {
        let ident = &field.ident;
        let wire_name = &field.wire_name;
        quote! {
            let value = #bluth::__private::serde_json::to_value(&self.#ident)
                .map_err(|err| #bluth::Error::Serialize(err.to_string()))?;
            values.insert(#wire_name.to_string(), value);
        }
    });

    let deserialize_fields = fields.iter().map(|field| {
        let ident = &field.ident;
        let const_ident = &field.const_ident;
        if is_option_type(&field.ty) {
            quote! {
                #ident: map.optional_signal(Self::#const_ident)?
            }
        } else {
            quote! {
                #ident: map.signal(Self::#const_ident)?
            }
        }
    });

    Ok(quote! {
        impl #impl_generics #name #ty_generics #where_clause {
            #(#key_consts)*
        }

        impl #impl_generics #bluth::Signals for #name #ty_generics #where_clause {
            fn write_signals_json(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str("{")?;
                #(#stream_entries)*
                f.write_str("}")
            }

            fn signal_map(&self) -> ::core::result::Result<#bluth::SignalMap, #bluth::Error> {
                let mut values = #bluth::__private::serde_json::Map::new();
                #(#serialize_entries)*
                ::core::result::Result::Ok(#bluth::SignalMap { values })
            }

            fn from_signal_map(map: &#bluth::SignalMap) -> ::core::result::Result<Self, #bluth::Error> {
                ::core::result::Result::Ok(Self {
                    #(#deserialize_fields),*
                })
            }
        }
    })
}
