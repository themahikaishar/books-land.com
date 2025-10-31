use crate::errors::Error;
use axum::Json;
use axum::response::{Response, IntoResponse};
use serde_json::json;



/// Response Mapper
/// 
/// A middlware from mapping responses
/// from better context.
/// 
/// Hides server's faults and weakness, and
/// returns safe error contexts to client;
pub async fn response_mapper(
  // auth_context: Option<AuthContext>,
  // uri: Uri,
  // req_method: Method,
  res: Response,
) -> Response {
  let service_error = res.extensions().get::<Error>();
  let client_error = service_error.map(|err| err.client_error());

  let new_response = client_error.map(|(status_code, client_error)| {
      let body = json!({
          "error": {
              "type": client_error.to_string(),
          }
      });

      (status_code, Json(body)).into_response()
  });

  // TODO: logger (mapping error)

  new_response.unwrap_or(res)
}
