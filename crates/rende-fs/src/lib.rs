#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::JsFuture;
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::Uint8Array;
#[cfg(target_arch = "wasm32")]
use web_sys::{Request, RequestInit, Response};

pub async fn read_to_string_async(path: &str) -> std::io::Result<String> {
  #[cfg(not(target_arch = "wasm32"))]
  {
    tokio::fs::read_to_string(path).await
  }

  #[cfg(target_arch = "wasm32")]
  {
    let response: Response = js_fetch(path).await?;
    let as_string = response
      .text()
      .map_err(|error| std::io::Error::other(format!("{error:?}")))?
      .await
      .map_err(|error| std::io::Error::other(format!("{error:?}")))?
      .as_string()
      .unwrap_or_default();

    Ok(as_string)
  }
}

pub async fn read_async(path: &str) -> std::io::Result<Vec<u8>> {
  #[cfg(not(target_arch = "wasm32"))]
  {
    tokio::fs::read(path).await
  }

  #[cfg(target_arch = "wasm32")]
  {
    let response: Response = js_fetch(path).await?;

    let array_buffer = response
      .array_buffer()
      .map_err(|error| std::io::Error::other(format!("{error:?}")))?
      .await
      .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    let uint8_array = Uint8Array::new(&array_buffer);
    let vec = uint8_array.to_vec();

    Ok(vec)
  }
}

#[cfg(target_arch = "wasm32")]
async fn js_fetch(path: &str) -> std::io::Result<Response> {
  let request_options = RequestInit::new();
  request_options.set_method("GET");

  let request = Request::new_with_str_and_init(path, &request_options)
    .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
  let window = web_sys::window().ok_or(std::io::Error::other("Could not fetch JS Window"))?;
  let response: Response = JsFuture::from(window.fetch_with_request(&request))
    .await
    .map_err(|error| std::io::Error::other(format!("{error:?}")))?
    .dyn_into()
    .map_err(|error| std::io::Error::other(format!("{error:?}")))?;

  assert!(response.is_instance_of::<Response>());

  Ok(response)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[cfg(target_arch = "wasm32")]
  use wasm_bindgen_test::*;
  #[cfg(target_arch = "wasm32")]
  wasm_bindgen_test_configure!(run_in_browser);

  #[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
  #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
  async fn read_to_string() {
    let path = "./test_assets/foo.txt";
    let file_contents = read_to_string_async(path).await.unwrap();

    assert_eq!(file_contents, String::from("bar"));
  }

  #[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
  #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
  async fn read_binary() {
    let path = "./test_assets/binary";
    let file_contents = read_async(path).await.unwrap();

    assert_eq!(file_contents, vec![1, 2, 3]);
  }
}
