use impl_query_data::_macro as impl_query_data_macro;
mod impl_query_data;

use impl_bundle::_macro as impl_bundle_macro;
mod impl_bundle;

use derive_component::_macro as derive_component_macro;
mod derive_component;

#[proc_macro]
/// Implements QueryData for ComponentAccess tuples of the provided length.
/// Takes in a single integer as an argument that specifies what length of tuple should be impl'd.
/// This argument must be >1
pub fn impl_query_data(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
  impl_query_data_macro(input)
}

#[proc_macro]
/// Implements Bundle for Component tuples of the provided length.
/// Takes in a single integer as an argument that specifies what length of tuple should be impl'd.
/// This argument must be >1
pub fn impl_bundle(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
  impl_bundle_macro(input)
}

#[proc_macro_derive(Component)]
pub fn derive_component(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
  derive_component_macro(input)
}
