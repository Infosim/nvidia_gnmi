use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input};

#[proc_macro_derive(YangContainer)]
pub fn derive_yang_container(input: TokenStream) -> TokenStream {
  let input = parse_macro_input!(input as DeriveInput);
  let struct_name = &input.ident;

  let Data::Struct(data_struct) = &input.data else {
    return syn::Error::new_spanned(struct_name, "YangContainer can only be derived for structs")
      .to_compile_error()
      .into();
  };

  let Fields::Named(fields) = &data_struct.fields else {
    return syn::Error::new_spanned(struct_name, "YangContainer requires named fields")
      .to_compile_error()
      .into();
  };

  let field_names = fields.named.iter().map(|f| {
    let name_str = f.ident.as_ref().unwrap().to_string();
    quote! {
      #name_str
    }
  });

  let match_arms = fields.named.iter().map(|f| {
    let name = f.ident.as_ref().unwrap();
    let name_str = name.to_string();
    quote! {
        #name_str => Some(&self.#name),
    }
  });

  let all_fields = fields.named.iter().map(|f| {
    let name = f.ident.as_ref().unwrap();
    let name_str = name.to_string();
    quote! {
        (#name_str, &self.#name)
    }
  });

  let expanded = quote! {
      impl YangContainer for #struct_name {

          fn get_field_names(&self) -> &'static [&'static str] {
            &[
              #(#field_names),*
            ]
          }

          fn get_value(&self, name: &str) -> Option<&dyn yang_model::YangElement> {
              match name {
                  #(#match_arms)*
                  _ => None,
              }
          }

          fn all_values(&self) -> Vec<(&'static str, &dyn yang_model::YangElement)> {
              let all: Vec<(&'static str, &dyn yang_model::YangElement)> = vec![
                  #(#all_fields),*
              ];
              all.into_iter().filter(|(_, v)| v.is_present()).collect()
          }
      }
  };

  TokenStream::from(expanded)
}
