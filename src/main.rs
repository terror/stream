use {
  crate::{
    arguments::Arguments,
    assets::Assets,
    auth::{AuthRedirect, OAuthClient, SESSION_COOKIE},
    db::Db,
    error::Error,
    post::Post,
    server::Server,
    session::Session,
    state::State,
    subcommand::Subcommand,
    user::{StoredUser, User},
  },
  anyhow::anyhow,
  axum::{
    Json,
    extract::{
      FromRef, FromRequestParts, OptionalFromRequestParts, Path, Query,
      State as AppState,
    },
    response::{IntoResponse, Redirect, Response},
    routing::Router,
    routing::{get, post},
  },
  axum_extra::extract::cookie::{Cookie, CookieJar, SameSite},
  chrono::prelude::*,
  clap::Parser,
  dotenvy::dotenv,
  futures::stream::TryStreamExt,
  http::{StatusCode, header::ACCEPT, request::Parts},
  log::{debug, error, info},
  mongodb::{
    Client, Collection, Database, IndexModel,
    bson::{self, Document, doc},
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
    time::SystemTime,
  },
  time::Duration,
  tokio::net::TcpListener,
  tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
  },
  typeshare::typeshare,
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
mod session;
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
