use super::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[typeshare]
pub(crate) struct Post {
  #[serde(rename = "_id")]
  pub(crate) id: String,
  pub(crate) title: Option<String>,
  #[typeshare(serialized_as = "String")]
  pub(crate) timestamp: DateTime<Utc>,
  pub(crate) content: String,
  pub(crate) tags: Vec<String>,
}
