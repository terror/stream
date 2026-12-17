use super::*;

pub(crate) const SESSION_COOKIE: &str = "session";

const STATE_COOKIE: &str = "oauth_state";

pub(crate) type OAuthClient = BasicClient<
  EndpointSet,
  EndpointNotSet,
  EndpointNotSet,
  EndpointNotSet,
  EndpointSet,
>;

pub(crate) struct AuthRedirect;

impl IntoResponse for AuthRedirect {
  fn into_response(self) -> Response {
    Redirect::temporary("/api/auth/login").into_response()
  }
}

#[derive(Debug, Deserialize)]
pub(crate) struct AuthRequest {
  code: String,
  state: String,
}

fn cookie(
  name: &'static str,
  value: String,
  max_age: Duration,
  secure: bool,
) -> Cookie<'static> {
  Cookie::build((name, value))
    .http_only(true)
    .max_age(max_age)
    .path("/")
    .same_site(SameSite::Lax)
    .secure(secure)
    .build()
}

fn removal(name: &'static str) -> Cookie<'static> {
  Cookie::build(name).path("/").build()
}

fn verify_state(jar: &CookieJar, state: &str) -> Result {
  if jar.get(STATE_COOKIE).map(Cookie::value) != Some(state) {
    return Err(Error(anyhow!("Invalid OAuth state")));
  }

  Ok(())
}

async fn github_user(state: &State, code: &str) -> Result<User> {
  #[derive(Deserialize)]
  struct AccessToken {
    access_token: String,
  }

  let client = &state.oauth_client;

  let redirect_uri = client.redirect_uri().expect("Missing redirect url");

  let token = state
    .request_client
    .post(client.token_uri().as_str())
    .header(ACCEPT, "application/json")
    .form(&[
      ("client_id", client.client_id().as_str()),
      ("client_secret", &state.client_secret),
      ("code", code),
      ("redirect_uri", redirect_uri.as_str()),
    ])
    .send()
    .await?
    .json::<AccessToken>()
    .await?;

  Ok(
    state
      .request_client
      .get("https://api.github.com/user")
      .bearer_auth(token.access_token)
      .send()
      .await?
      .json::<User>()
      .await?,
  )
}

pub(crate) async fn login(
  AppState(state): AppState<State>,
  jar: CookieJar,
) -> impl IntoResponse {
  let (url, csrf_token) = state
    .oauth_client
    .authorize_url(CsrfToken::new_random)
    .url();

  let cookie = cookie(
    STATE_COOKIE,
    csrf_token.into_secret(),
    Duration::minutes(10),
    state.secure_cookies,
  );

  (jar.add(cookie), Redirect::to(url.as_str()))
}

pub(crate) async fn authorized(
  Query(query): Query<AuthRequest>,
  AppState(state): AppState<State>,
  jar: CookieJar,
) -> Result<impl IntoResponse> {
  verify_state(&jar, &query.state)?;

  let session = Session::new(github_user(&state, &query.code).await?);

  state.db.add_session(&session).await?;

  let cookie = cookie(
    SESSION_COOKIE,
    session.id,
    Session::DURATION,
    state.secure_cookies,
  );

  Ok((
    jar.remove(removal(STATE_COOKIE)).add(cookie),
    Redirect::to(&state.client_url),
  ))
}

pub(crate) async fn logout(
  AppState(state): AppState<State>,
  jar: CookieJar,
) -> Result<impl IntoResponse> {
  if let Some(cookie) = jar.get(SESSION_COOKIE) {
    state.db.delete_session(cookie.value()).await?;
  }

  Ok((
    jar.remove(removal(SESSION_COOKIE)),
    Redirect::to(&state.client_url),
  ))
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn cookie_attributes() {
    assert_eq!(
      cookie("foo", "bar".into(), Duration::minutes(1), true).to_string(),
      "foo=bar; HttpOnly; SameSite=Lax; Secure; Path=/; Max-Age=60",
    );
  }

  #[test]
  fn state_verification() {
    #[track_caller]
    fn case(jar: &CookieJar, state: &str, expected: Result<(), &str>) {
      assert_eq!(
        verify_state(jar, state).map_err(|error| error.to_string()),
        expected.map_err(str::to_string),
      );
    }

    let jar = CookieJar::new().add(Cookie::new(STATE_COOKIE, "foo"));

    case(&jar, "foo", Ok(()));
    case(&jar, "bar", Err("Invalid OAuth state"));
    case(&CookieJar::new(), "foo", Err("Invalid OAuth state"));
  }
}
