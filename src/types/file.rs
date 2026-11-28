#[derive(serde::Serialize, serde::Deserialize)]
pub struct Filecmds {
    pub name: String,
    #[serde(default)]
    pub cmdunix: String,
    #[serde(default)]
    pub cmdwind: String,
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub error: String,
    #[serde(default)]
    pub warn: String,
}
#[derive(serde::Serialize, serde::Deserialize,Clone)]
pub struct Filebook {
    pub path: String,
}
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Fileusers {
    pub id: String,
    #[serde(default)]
    pub rank: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub desc: String,
}
#[derive(serde::Serialize, serde::Deserialize, Default)]
pub struct File {
    pub version: String,
    pub magic: String,
    pub name: String,
    pub ver: String,
    #[serde(default)]
    pub fullname: String,
    #[serde(default)]
    pub lang: String,
    #[serde(default)]
    pub buildsystem: String,
    #[serde(default)]
    pub teamname: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub cmds: Vec<Filecmds>,
    #[serde(default)]
    pub users: Vec<Fileusers>,
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub repo: String,
    pub book: Option<Filebook>,
}
