use super::*;

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct Session {
  #[serde(rename = "_id")]
  pub(crate) id: String,
  pub(crate) expires_at: bson::DateTime,
  pub(crate) user: User,
}

impl Session {
  pub(crate) const DURATION: Duration = Duration::weeks(1);

  pub(crate) fn new(user: User) -> Self {
    Self {
      id: Uuid::new_v4().to_string(),
      expires_at: bson::DateTime::from_system_time(
        SystemTime::now() + Self::DURATION,
      ),
      user,
    }
  }
}
