use super::*;

const ADMINS: [u64; 1] = [31192478];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct User {
  pub(crate) id: u64,
  pub(crate) login: String,
  pub(crate) name: Option<String>,
  pub(crate) bio: Option<String>,
  pub(crate) avatar_url: Option<String>,
  pub(crate) url: Option<String>,
}

impl User {
  pub(crate) fn is_admin(&self) -> bool {
    ADMINS.contains(&self.id)
  }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoredUser {
  pub(crate) login: String,
  pub(crate) name: Option<String>,
  pub(crate) bio: Option<String>,
  pub(crate) avatar_url: Option<String>,
  pub(crate) url: Option<String>,
  pub(crate) is_admin: bool,
}

pub(crate) async fn get_user(
  AppState(db): AppState<Arc<Db>>,
  user: Option<User>,
) -> Result<impl IntoResponse> {
  match user {
    Some(user) => Ok(Json(db.load_user(user).await?)),
    None => Err(Error(anyhow!("User isn't logged in"))),
  }
}

impl<S> FromRequestParts<S> for User
where
  Arc<Db>: FromRef<S>,
  S: Send + Sync,
{
  type Rejection = AuthRedirect;

  async fn from_request_parts(
    parts: &mut Parts,
    state: &S,
  ) -> Result<Self, Self::Rejection> {
    <Self as OptionalFromRequestParts<S>>::from_request_parts(parts, state)
      .await?
      .ok_or(AuthRedirect)
  }
}

impl<S> OptionalFromRequestParts<S> for User
where
  Arc<Db>: FromRef<S>,
  S: Send + Sync,
{
  type Rejection = AuthRedirect;

  async fn from_request_parts(
    parts: &mut Parts,
    state: &S,
  ) -> Result<Option<Self>, Self::Rejection> {
    let jar = CookieJar::from_headers(&parts.headers);

    let Some(cookie) = jar.get(COOKIE_NAME) else {
      return Ok(None);
    };

    match Arc::<Db>::from_ref(state)
      .find_session(cookie.value())
      .await
    {
      Ok(session) => Ok(session.map(|session| session.user)),
      Err(error) => {
        log::error!("Unexpected error loading session: {error}");
        Err(AuthRedirect)
      }
    }
  }
}
