use impl_query_data::_macro as impl_query_data_macro;
mod impl_query_data;

#[proc_macro]
/// Implements QueryData for ComponentAccess tuples of the provided length.
/// Takes in a single integer as an argument that specifies what length of tuple should be impl'd.
/// This argument must be >1
pub fn impl_query_data(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
  impl_query_data_macro(input)
}
