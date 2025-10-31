use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use crate::database::Id;

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, Clone, Serialize)]
pub enum Error {
    // Database
    DatabaseFailToConnect,
    
    // Auth
    LoginFail,

    //
    AuthFailNoAuthToken,
    AuthFailTokenWrongFormat,

    //
    FailToCreate { name: String },
    FaileToFetch { name: String },
    FailToFetchAll { name: String },
    NotFound { name: String, id: Id },

    //
    None,
}

impl IntoResponse for Error {
  fn into_response(self) -> Response {
    // TODO: logger (into error)

    // placeholder for stroing the error inside.
    let mut response = StatusCode::INTERNAL_SERVER_ERROR.into_response();

    response.extensions_mut().insert(self);

    response
  }
}

impl Error {
    pub fn client_error(&self) -> (StatusCode, ClientError) {
        match self {
            Error::LoginFail => (StatusCode::FORBIDDEN, ClientError::LoginFail),

            // Auth
            Error::AuthFailNoAuthToken | Error::AuthFailTokenWrongFormat => {
                (StatusCode::FORBIDDEN, ClientError::NoAuth)
            }

            //
            Error::NotFound { .. } => (StatusCode::BAD_REQUEST, ClientError::InvalidParams),

            // Fallback
            _ => (StatusCode::INTERNAL_SERVER_ERROR, ClientError::ServerError),
        }
    }
}


#[derive(Debug, Clone, Serialize)]
pub enum ClientError {
    LoginFail,
    NoAuth,
    InvalidParams,
    ServerError,
}

impl std::string::ToString for ClientError {
    fn to_string(&self) -> String {
        match self {
            ClientError::LoginFail => "Login Fail".to_string(),
            _=> "".to_string()
        }
    }
}
