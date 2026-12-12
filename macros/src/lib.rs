use proc_macro2::Span;
use quote::quote;
use syn::{Ident, LitInt, parse::Parse, parse_macro_input};

struct ComponentAccessMacro {
  num_components: LitInt,
}

impl Parse for ComponentAccessMacro {
  fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
    let num_components: LitInt = input.parse()?;

    Ok(Self { num_components })
  }
}

#[proc_macro]
/// Implements QueryData for ComponentAccess tuples of the provided length.
/// Takes in a single integer as an argument that specifies what length of tuple should be impl'd.
/// This argument must be >1
pub fn impl_query_data(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
  let ast = parse_macro_input!(input as ComponentAccessMacro);
  let ComponentAccessMacro {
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

  _impl_query_data(num_components).into()
}

fn _impl_query_data(num_components: usize) -> proc_macro2::TokenStream {
  let type_names: Vec<_> = (1..=num_components)
    .map(|i| Ident::new(&format!("C{i}"), Span::call_site()))
    .collect();

  let type_var_names: Vec<_> = (1..=num_components)
    .map(|i| Ident::new(&format!("c{i}_type"), Span::call_site()))
    .collect();

  let list_names: Vec<_> = (1..=num_components)
    .map(|i| Ident::new(&format!("c{i}_list"), Span::call_site()))
    .collect();

  let matches_names: Vec<_> = (1..=num_components)
    .map(|i| Ident::new(&format!("c{i}_matches"), Span::call_site()))
    .collect();

  let mut matches_iter = matches_names.iter();
  let first_match_name = matches_iter.next().unwrap();

  let zip_chain = matches_iter.fold(
    quote! { #first_match_name },
    |acc, name| quote! { #acc.zip(#name) },
  );

  let mut component_iter = type_var_names.iter();
  let first_component_name = component_iter.next().unwrap();

  let tuple_match_pattern = component_iter.fold(
    quote! { (entity, #first_component_name) },
    |acc, name| quote! { (#acc, (_, #name)) },
  );

  let coercions = type_names
    .iter()
    .zip(type_var_names.iter())
    .map(|(ty, name)| quote! { #ty::coerce(#name?) });

  let zip_output = quote! {
    #zip_chain
      .filter_map(|#tuple_match_pattern| {
        Some(
          (
            entity,
            (
              #(#coercions),*
            )
          )
        )
      })
      .collect()
  };

  let output = quote! {
    impl<#(#type_names: ComponentAccess),*> QueryData for (#(#type_names),*) {
      type Item<'a> = (
        #(#type_names::Ref<'a>),*
      );
      type Lists<'a> = (
        #(
          &'a mut ComponentList<#type_names::Component>
        ),*
      );

      fn get_lists<'a>(
        components: &'a mut wgpu::naga::FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
      ) -> Option<Self::Lists<'a>> {
        #(
          let #type_var_names = TypeId::of::<#type_names::Component>();
        )*

        let mut types = wgpu::naga::FastHashSet::<TypeId>::default();

        #(types.insert(#type_var_names);)*

        if types.len() != #num_components {
          return None;
        }

        let [
          #(
            #list_names
          ),*
        ] = components.get_disjoint_mut([
          #(
            &#type_var_names
          ),*
        ]);

        #(
          let #list_names = #list_names?.as_any_mut().downcast_mut()?;
        )*

        Some((
          #(
            #list_names
          ),*
        ))
      }

      fn fetch<'a>(
        components: &'a mut wgpu::naga::FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
        entities: &'a [Entity],
      ) -> Vec<(Entity, Self::Item<'a>)>{
        let (
          #(
            #list_names
          ),*
        ) = match Self::get_lists(components) {
          Some(list) => list,
          None => return Vec::new(),
        };

        #(
          let #matches_names = #list_names.get_mut_multiple(entities);
        )*

        #zip_output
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
    let output = _impl_query_data(3);

    let file: syn::File = syn::parse2(output).unwrap();

    println!();
    println!("{}", prettyplease::unparse(&file));
  }
}
