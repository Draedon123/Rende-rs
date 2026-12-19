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
  let list_indices = (0..num_components).map(|i| LitInt::new(&format!("{i}"), Span::call_site()));
  let query_iter_name = Ident::new(&format!("QueryIter{num_components}"), Span::call_site());

  let type_names: Vec<_> = (1..=num_components)
    .map(|i| Ident::new(&format!("C{i}"), Span::call_site()))
    .collect();

  let type_names_lowercase: Vec<_> = (1..=num_components)
    .map(|i| Ident::new(&format!("c{i}"), Span::call_site()))
    .collect();

  let type_var_names: Vec<_> = (1..=num_components)
    .map(|i| Ident::new(&format!("c{i}_type"), Span::call_site()))
    .collect();

  let list_names: Vec<_> = (1..=num_components)
    .map(|i| Ident::new(&format!("c{i}_list"), Span::call_site()))
    .collect();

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
        components: &'a mut naga::FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
      ) -> Option<Self::Lists<'a>> {
        #(
          let #type_var_names = TypeId::of::<#type_names::Component>();
        )*

        let mut types = naga::FastHashSet::<TypeId>::default();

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
        components: &'a mut naga::FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
        entities: &'a [Entity],
      ) -> impl Iterator<Item = (Entity, Self::Item<'a>)>{
        #query_iter_name::<'a, #(#type_names),*>::new(Self::get_lists(components), entities)
      }
    }

    pub struct #query_iter_name<'a, #(#type_names: ComponentAccess),*> {
      #(#list_names: *mut ComponentList<#type_names::Component>,)*
      entities: std::slice::Iter<'a, Entity>,
      queried_entities: naga::FastHashSet<Entity>,
    }

    impl<'a, #(#type_names: ComponentAccess),*> #query_iter_name<'a, #(#type_names),*> {
      pub fn new(
        lists: Option<(
          #(&'a mut ComponentList<#type_names::Component>,)*
        )>,
        entities: &'a[Entity],
      ) -> Self {
        match lists {
          Some(lists) => Self {
            #(#list_names: lists.#list_indices,)*
            entities: entities.iter(),
            queried_entities: naga::FastHashSet::default(),
          },
          None => Self {
            #(#list_names: std::ptr::null_mut(),)*
            entities: [].iter(),
            queried_entities: naga::FastHashSet::default(),
          },
        }
      }
    }

    impl<'a, #(#type_names: ComponentAccess),*> Iterator for #query_iter_name<'a, #(#type_names),*> {
      type Item = (Entity, (
        #(#type_names::Ref<'a>),*
      ));

      fn next(&mut self) -> Option<Self::Item> {
        loop {
          let entity = self.entities.next()?;

          if self.queried_entities.contains(entity) {
            log::warn!("Duplicate entities passed into QueryIter{}: {:?}", #num_components, entity);

            continue;
          };

          // SAFETY:
          //
          // - A component must not be yielded twice. This happens when the same entity is passed in,
          // which is prevented above, or if two entities share the same component, which is currently
          // impossible since ComponentList::add takes ownership of the component being added.
          // - `self.cx_list` must be valid pointers. They are only `null_mut` if `self.entities` is an
          // empty iterator, in which case, this block is never reached
          // - `self.cx_list` should not be mutated while this exists. This will never happen since
          // QueryIter::new takes in an exclusive mutable reference to the lists
          unsafe {
            #(
              let Some(#type_names_lowercase) = (*self. #list_names).get_mut(entity) else {
                continue;
              };
            )*

            return Some((
              *entity,
              (
                #(#type_names::coerce(#type_names_lowercase)),*
              )
            ));
          }
        }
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
    let output = _impl_query_data(4);

    let file: syn::File = syn::parse2(output).unwrap();

    println!();
    println!("{}", prettyplease::unparse(&file));
  }
}
