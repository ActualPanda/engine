extern crate proc_macro;

use proc_macro::TokenStream;
use quote::quote;

use syn::{DeriveInput, GenericParam, Generics, parse_macro_input, parse_quote};

#[proc_macro_derive(Component)]
pub fn derive_component(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = input.ident;
    let mut generics = input.generics;
    add_trait_bounds(&mut generics);
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let expanded = quote! {
        impl #impl_generics engine::ecs::component::Component for #name #ty_generics #where_clause {}
    };

    TokenStream::from(expanded)
}

fn add_trait_bounds(generics: &mut Generics) {
    for param in &mut generics.params {
        if let GenericParam::Type(type_param) = param {
            type_param.bounds.push(parse_quote!(Clone));
            type_param.bounds.push(parse_quote!(Send));
            type_param.bounds.push(parse_quote!(Sync));
            type_param.bounds.push(parse_quote!('static));
        }
    }
}
