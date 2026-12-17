use super::*;

pub(crate) const COOKIE_NAME: &str = "session";

const STATE_COOKIE_NAME: &str = "oauth_state";

const STATE_COOKIE_PATH: &str = "/api/auth";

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
  pub(crate) code: String,
  pub(crate) state: String,
}

fn new_cookie(
  name: &'static str,
  value: String,
  path: &'static str,
  max_age: Duration,
  secure: bool,
) -> Cookie<'static> {
  Cookie::build((name, value))
    .http_only(true)
    .max_age(max_age)
    .path(path)
    .same_site(SameSite::Lax)
    .secure(secure)
    .build()
}

fn verify_state(jar: &CookieJar, state: &str) -> Result {
  if jar.get(STATE_COOKIE_NAME).map(Cookie::value) == Some(state) {
    Ok(())
  } else {
    Err(Error(anyhow!("Invalid OAuth state")))
  }
}

pub(crate) async fn login(
  AppState(state): AppState<State>,
  jar: CookieJar,
) -> impl IntoResponse {
  let (url, csrf_token) = state
    .oauth_client
    .authorize_url(CsrfToken::new_random)
    .url();

  (
    jar.add(new_cookie(
      STATE_COOKIE_NAME,
      csrf_token.into_secret(),
      STATE_COOKIE_PATH,
      Duration::minutes(10),
      state.secure_cookies,
    )),
    Redirect::to(url.as_str()),
  )
}

#[derive(Debug, Deserialize)]
#[allow(unused)]
struct AccessTokenResponse {
  access_token: String,
  token_type: String,
  scope: String,
}

pub(crate) async fn authorized(
  Query(query): Query<AuthRequest>,
  AppState(state): AppState<State>,
  jar: CookieJar,
) -> Result<impl IntoResponse> {
  verify_state(&jar, &query.state)?;

  debug!("Fetching token from oauth client...");

  let client_id = state.oauth_client.client_id().to_string();

  let redirect_uri = state
    .oauth_client
    .redirect_uri()
    .expect("Missing redirect url")
    .to_string();

  let params = [
    ("client_id", client_id.as_str()),
    ("client_secret", &state.client_secret),
    ("code", &query.code),
    ("redirect_uri", redirect_uri.as_str()),
  ];

  let response = state
    .request_client
    .post("https://github.com/login/oauth/access_token")
    .form(&params)
    .header("Accept", "application/json")
    .send()
    .await?
    .json::<AccessTokenResponse>()
    .await?;

  let user = state
    .request_client
    .get("https://api.github.com/user")
    .bearer_auth(response.access_token)
    .send()
    .await?
    .json::<User>()
    .await?;

  debug!("Inserting session into database...");

  let session = Session::new(user);

  state.db.add_session(&session).await?;

  debug!("User authorized, redirecting to client...");

  Ok((
    jar
      .remove(Cookie::build(STATE_COOKIE_NAME).path(STATE_COOKIE_PATH))
      .add(new_cookie(
        COOKIE_NAME,
        session.id,
        "/",
        Session::DURATION,
        state.secure_cookies,
      )),
    Redirect::to(&state.client_url),
  ))
}

pub(crate) async fn logout(
  AppState(state): AppState<State>,
  jar: CookieJar,
) -> Result<impl IntoResponse> {
  if let Some(cookie) = jar.get(COOKIE_NAME) {
    debug!("Destroying session...");
    state.db.delete_session(cookie.value()).await?;
  }

  Ok((
    jar.remove(Cookie::build(COOKIE_NAME).path("/")),
    Redirect::to(&state.client_url),
  ))
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn cookie_attributes() {
    #[track_caller]
    fn case(secure: bool, expected: &str) {
      assert_eq!(
        new_cookie("foo", "bar".into(), "/baz", Duration::minutes(1), secure)
          .to_string(),
        expected,
      );
    }

    case(
      false,
      "foo=bar; HttpOnly; SameSite=Lax; Path=/baz; Max-Age=60",
    );
    case(
      true,
      "foo=bar; HttpOnly; SameSite=Lax; Secure; Path=/baz; Max-Age=60",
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

    let jar = CookieJar::new().add(Cookie::new(STATE_COOKIE_NAME, "foo"));

    case(&jar, "foo", Ok(()));
    case(&jar, "bar", Err("Invalid OAuth state"));
    case(&CookieJar::new(), "foo", Err("Invalid OAuth state"));
  }
}
