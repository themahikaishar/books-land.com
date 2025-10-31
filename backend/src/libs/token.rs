use crate::errors::{Result, Error};
use crate::database::Id;
use lazy_regex::regex_captures;

/// CreateToken
/// 
/// token must follow `user-[user-id].[expiration].[signature]`
pub fn create_token(user_id: Id) -> Result<String> {
  Ok(format!("user-{user_id}-expreation-signature"))
}


/// ParseToken
/// 
/// `user-[user-id].[expiration].[signature]`
pub fn parse_token(token: &str) -> Result<(Id, String, String)> {
  let (_token, user_id, exp, sign) = regex_captures!(r#"^user-(\d+)\.(.+)\.(.+)"#, token)
      .ok_or(Error::AuthFailTokenWrongFormat)?;

  let user_id = user_id
      .parse::<Id>()
      .map_err(|_| Error::AuthFailTokenWrongFormat)?;

  Ok((user_id, exp.to_string(), sign.to_string()))
}
