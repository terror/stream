use super::*;

#[derive(Debug, Clone)]
pub(crate) struct State {
  pub(crate) client_url: String,
  pub(crate) client_secret: String,
  pub(crate) db: Arc<Db>,
  pub(crate) oauth_client: OAuthClient,
  pub(crate) request_client: reqwest::Client,
  pub(crate) secure_cookies: bool,
}

impl FromRef<State> for Arc<Db> {
  fn from_ref(state: &State) -> Self {
    state.db.clone()
  }
}
impl FromRef<State> for OAuthClient {
  fn from_ref(state: &State) -> Self {
    state.oauth_client.clone()
  }
}

impl State {
  pub(crate) fn new(db: Arc<Db>) -> Result<Self> {
    let client_secret = env::var("GITHUB_CLIENT_SECRET")
      .expect("Missing GITHUB_CLIENT_SECRET environment variable.");

    let redirect_url =
      RedirectUrl::new(env::var("GITHUB_REDIRECT_URL").unwrap_or_else(|_| {
        "http://127.0.0.1:8080/api/auth/authorized".into()
      }))
      .expect("Invalid redirect url.");

    let secure_cookies = redirect_url.url().scheme() == "https";

    Ok(Self {
      client_url: env::var("CLIENT_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:5173".into()),
      client_secret: client_secret.clone(),
      db,
      oauth_client: BasicClient::new(ClientId::new(
        env::var("GITHUB_CLIENT_ID")
          .expect("Missing GITHUB_CLIENT_ID environment variable."),
      ))
      .set_client_secret(ClientSecret::new(client_secret))
      .set_auth_uri(AuthUrl::new(env::var("AUTH_URL").unwrap_or_else(|_| {
        "https://github.com/login/oauth/authorize".into()
      }))?)
      .set_token_uri(
        TokenUrl::new(env::var("TOKEN_URL").unwrap_or_else(|_| {
          "https://github.com/login/oauth/access_token".into()
        }))
        .expect("Invalid token url."),
      )
      .set_auth_type(AuthType::RequestBody)
      .set_redirect_uri(redirect_url),
      request_client: reqwest::Client::builder()
        .user_agent(format!(
          "{}/{}",
          env!("CARGO_PKG_NAME"),
          env!("CARGO_PKG_VERSION")
        ))
        .build()?,
      secure_cookies,
    })
  }
}
