use {
  crate::{
    arguments::Arguments,
    assets::Assets,
    auth::{AuthRedirect, COOKIE_NAME, OAuthClient},
    db::Db,
    error::Error,
    post::Post,
    server::Server,
    state::State,
    subcommand::Subcommand,
    user::{StoredUser, User},
  },
  anyhow::anyhow,
  async_mongodb_session::MongodbSessionStore,
  async_session::{Session, SessionStore},
  axum::{
    Json, RequestPartsExt,
    extract::{
      FromRef, FromRequestParts, OptionalFromRequestParts, Path, Query,
      State as AppState,
    },
    response::{IntoResponse, Redirect, Response},
    routing::Router,
    routing::{get, post},
  },
  axum_extra::{
    TypedHeader, headers::Cookie, typed_header::TypedHeaderRejectionReason,
  },
  chrono::prelude::*,
  clap::Parser,
  dotenvy::dotenv,
  futures::stream::TryStreamExt,
  http::{
    HeaderMap, StatusCode,
    header::{self, SET_COOKIE},
    request::Parts,
  },
  log::{debug, error, info},
  mongodb::{
    Client, Database, IndexModel,
    bson::{Document, doc},
    options::{ClientOptions, IndexOptions, UpdateModifications},
    results::{CreateIndexResult, DeleteResult, InsertOneResult, UpdateResult},
  },
  oauth2::{
    AuthType, AuthUrl, ClientId, ClientSecret, CsrfToken, EndpointNotSet,
    EndpointSet, RedirectUrl, TokenUrl, basic::BasicClient,
  },
  serde::{Deserialize, Serialize},
  std::{
    env,
    fmt::{self, Display, Formatter},
    net::SocketAddr,
    path::PathBuf,
    process,
    sync::Arc,
    time::Duration,
  },
  tokio::net::TcpListener,
  tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
  },
  uuid::Uuid,
};

#[cfg(test)]
use std::sync::atomic::{AtomicUsize, Ordering};

mod arguments;
mod assets;
mod auth;
mod db;
mod error;
mod post;
mod posts;
mod search;
mod server;
mod state;
mod subcommand;
mod user;

type Result<T = (), E = Error> = std::result::Result<T, E>;

#[tokio::main]
async fn main() {
  env_logger::init();

  dotenv().ok();

  if let Err(error) = Arguments::parse().run().await {
    eprintln!("error: {error}");
    process::exit(1);
  }
}
