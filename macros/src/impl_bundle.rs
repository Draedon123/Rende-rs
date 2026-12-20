use proc_macro2::Span;
use quote::quote;
use syn::{Ident, LitInt, parse::Parse, parse_macro_input};

struct BundleMacro {
  num_components: LitInt,
}

impl Parse for BundleMacro {
  fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
    let num_components: LitInt = input.parse()?;

    Ok(Self { num_components })
  }
}

pub fn _macro(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
  let ast = parse_macro_input!(input as BundleMacro);

  let BundleMacro {
    num_components: num_components_token,
  } = ast;

  let num_components = match num_components_token.base10_parse::<usize>() {
    Ok(n) => n,
    Err(error) => return error.to_compile_error().into(),
  };

  if num_components <= 1 {
    return syn::Error::new(
      num_components_token.span(),
      "Number of components must be greater than 1",
    )
    .to_compile_error()
    .into();
  }

  _impl_bundle(num_components).into()
}

fn _impl_bundle(num_components: usize) -> proc_macro2::TokenStream {
  let component_indices =
    (0..num_components).map(|i| LitInt::new(&format!("{i}"), Span::call_site()));

  let type_names: Vec<_> = (1..=num_components)
    .map(|i| Ident::new(&format!("C{i}"), Span::call_site()))
    .collect();

  let output = quote! {
    impl <#(#type_names: Component),*> Bundle for (#(#type_names),*) {
      fn insert(self, world: &mut World, entity: &Entity) {
        #(
          world.insert(entity, self. #component_indices);
        )*
      }
    }
  };

  output
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_expansion() {
    let output = _impl_bundle(4);

    let file: syn::File = syn::parse2(output).unwrap();

    println!();
    println!("{}", prettyplease::unparse(&file));
  }
}
