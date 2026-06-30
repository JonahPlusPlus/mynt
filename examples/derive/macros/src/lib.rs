use mynt::*;
use proc_macro2::TokenStream;
use quote::quote;
use syn::spanned::Spanned;

mynt_macro_derive!(derive_to_bson_doc for ToBsonDocument => derive_to_bson_doc_impl);

fn derive_to_bson_doc_impl(input: TokenStream) -> TokenStream {
    let derive_input: syn::DeriveInput = syn::parse2(input).unwrap_or_quit();

    let span = derive_input.span();

    let ident = derive_input.ident;

    let syn::Data::Struct(data_struct) = derive_input.data else {
        bail!(span => "not a struct");
    };

    let is_array = matches!(data_struct.fields, syn::Fields::Unnamed(_));

    let add_elements: Vec<_> = data_struct
        .fields
        .members()
        .map(|f| match f {
            syn::Member::Named(ident) => {
                let e_name = ident.to_string();
                quote! {
                    .add_element(#e_name, &self.#ident)
                }
            }
            syn::Member::Unnamed(i) => {
                let e_name = i.index.to_string();
                quote! {
                    .add_element(#e_name, &self.#i)
                }
            }
        })
        .collect();

    quote! {
        impl ::derive_example::ToBsonDocument for #ident {
            const IS_ARRAY: bool = #is_array;

            fn to_bson_document(&self) -> ::bytes::Bytes {
                ::derive_example::DocumentBuilder::new()
                    #(#add_elements)*
                    .build()
            }
        }
    }
}
