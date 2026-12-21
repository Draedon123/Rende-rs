use quote::quote;
use syn::{DeriveInput, parse_macro_input};

pub fn _macro(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
  let ast = parse_macro_input!(input as DeriveInput);
  let struct_name = ast.ident;

  let output = quote! {
    impl Component for #struct_name {}
  };

  output.into()
}
