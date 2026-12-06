use crate::genre::Genre;
use crate::stats::Meta;
use anyhow::{Result, anyhow};
use reqwest::header::{ACCEPT, LOCATION};
use reqwest::redirect::Policy;
use reqwest::{Client, RequestBuilder, Response, Url};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

const BEATPORT_URL: &str = "https://www.beatport.com";
const API_HOST: &str = "https://api.beatport.com";
const API_URL: &str = "https://api.beatport.com/v4";
const DOCS_PATH: &str = "/docs/";
const LOGIN_PATH: &str = "/auth/login/";
const AUTHORIZE_PATH: &str = "/auth/o/authorize/";
const TOKEN_PATH: &str = "/auth/o/token/";
const REDIRECT_URI: &str = "https://api.beatport.com/v4/auth/o/post-message/";
const GENRES_PATH: &str = "/catalog/genres/";
const TRACKS_PATH: &str = "/catalog/tracks";
const RELEASES_PATH: &str = "/catalog/releases";
const API_TOP_PATH: &str = "/top/100/";
const TOP_PATH: &str = "/top-100";
const PER_PAGE: u16 = 100;
const RESULTS_FIELD: &str = "results";
const RELEASE_FIELD: &str = "release";
const ID_FIELD: &str = "id";
const ID_SEPARATOR: &str = ",";
const SCRIPT_TAG_START: &str = "<script src=\"";
const SCRIPT_TAG_END: &str = "\"";
const CLIENT_ID_START: &str = "API_CLIENT_ID: '";
const CLIENT_ID_END: &str = "'";
const CODE_FIELD: &str = "code";
const CLIENT_ID_FIELD: &str = "client_id";
const REDIRECT_URI_FIELD: &str = "redirect_uri";
const ACCESS_TOKEN_FIELD: &str = "access_token";
const USERNAME_ENV: &str = "BEATPORT_USERNAME";
const PASSWORD_ENV: &str = "BEATPORT_PASSWORD";
const JSON_MEDIA_TYPE: &str = "application/json";

static CLIENT: LazyLock<Client> = LazyLock::new(Client::new);

#[derive(Deserialize)]
struct ApiRelease {
    id: u64,
    track_count: usize,
}

async fn send(url: &str, request: RequestBuilder) -> Result<Response> {
    println!("Getting  {} ...", url);
    let response = request.send().await?.error_for_status()?;
    println!("Complete {}", url);

    Ok(response)
}

async fn get_text(url: &str) -> Result<String> {
    Ok(send(url, CLIENT.get(url)).await?.text().await?)
}

async fn get(url: &str, token: &str) -> Result<Value> {
    let request = CLIENT
        .get(url)
        .header(ACCEPT, JSON_MEDIA_TYPE)
        .bearer_auth(token);

    Ok(send(url, request).await?.json().await?)
}

async fn get_client_id() -> Result<String> {
    let docs = get_text(&format!("{API_URL}{DOCS_PATH}")).await?;

    for script_tag in docs.split(SCRIPT_TAG_START).skip(1) {
        let script_path = script_tag.split(SCRIPT_TAG_END).next().unwrap();
        let script = get_text(&format!("{API_HOST}{script_path}")).await?;
        if let Some(client_id) = script
            .split(CLIENT_ID_START)
            .nth(1)
            .and_then(|client_id| client_id.split(CLIENT_ID_END).next())
        {
            return Ok(client_id.to_string());
        }
    }

    Err(anyhow!("Missing client_id"))
}

async fn get_access_token(url: &str, request: RequestBuilder) -> Result<Arc<str>> {
    let access_token = send(url, request).await?.json::<Value>().await?;

    Ok(Arc::from(
        access_token
            .get(ACCESS_TOKEN_FIELD)
            .ok_or_else(|| anyhow!("Missing access_token"))?
            .as_str()
            .ok_or_else(|| anyhow!("Invalid access_token"))?
            .to_string(),
    ))
}

async fn get_account_token(username: &str, password: &str) -> Result<Arc<str>> {
    let client = Client::builder()
        .cookie_store(true)
        .redirect(Policy::none())
        .build()?;

    let client_id = get_client_id().await?;

    let url = format!("{API_URL}{LOGIN_PATH}");
    send(
        &url,
        client
            .post(&url)
            .header(ACCEPT, JSON_MEDIA_TYPE)
            .json(&serde_json::json!({ "username": username, "password": password })),
    )
    .await?;

    let url = format!("{API_URL}{AUTHORIZE_PATH}");
    let location = send(
        &url,
        client.get(&url).query(&[
            ("response_type", "code"),
            (CLIENT_ID_FIELD, client_id.as_str()),
            (REDIRECT_URI_FIELD, REDIRECT_URI),
        ]),
    )
    .await?
    .headers()
    .get(LOCATION)
    .ok_or_else(|| anyhow!("Missing Location"))?
    .to_str()?
    .to_string();
    let code = Url::parse(REDIRECT_URI)?
        .join(&location)?
        .query_pairs()
        .find(|(key, _)| key == CODE_FIELD)
        .map(|(_, code)| code.into_owned())
        .ok_or_else(|| anyhow!("Missing code"))?;

    let url = format!("{API_URL}{TOKEN_PATH}");

    get_access_token(
        &url,
        client.post(&url).header(ACCEPT, JSON_MEDIA_TYPE).form(&[
            (CLIENT_ID_FIELD, client_id.as_str()),
            (CODE_FIELD, code.as_str()),
            (REDIRECT_URI_FIELD, REDIRECT_URI),
            ("grant_type", "authorization_code"),
        ]),
    )
    .await
}

pub async fn get_token() -> Result<Arc<str>> {
    let username = std::env::var(USERNAME_ENV).unwrap_or_default();
    let password = std::env::var(PASSWORD_ENV).unwrap_or_default();
    if username.is_empty() || password.is_empty() {
        return Err(anyhow!("Missing {USERNAME_ENV} or {PASSWORD_ENV}"));
    }

    get_account_token(&username, &password).await
}

pub async fn get_genres(token: Arc<str>) -> Result<Vec<Genre>> {
    let url = format!("{API_URL}{GENRES_PATH}?per_page={PER_PAGE}");
    let json = get(&url, &token).await?;

    Ok(crate::genre::get_genres(&json))
}

pub struct TopPage {
    pub meta: Meta,
    pub json: Value,
    pub release_track_counts: HashMap<u64, usize>,
}

fn get_release_ids(json: &Value) -> Vec<u64> {
    let mut ids = vec![];

    for value in json[RESULTS_FIELD].as_array().into_iter().flatten() {
        if let Some(id) = value[RELEASE_FIELD][ID_FIELD].as_u64()
            && !ids.contains(&id)
        {
            ids.push(id);
        }
    }

    ids
}

async fn get_release_track_counts(json: &Value, token: &str) -> Result<HashMap<u64, usize>> {
    let ids = get_release_ids(json);
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let ids = ids
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(ID_SEPARATOR);
    let url = format!("{API_URL}{RELEASES_PATH}?id={ids}&per_page={PER_PAGE}");
    let json = get(&url, token).await?;

    Ok(json[RESULTS_FIELD]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|value| ApiRelease::deserialize(value).ok())
        .map(|release| (release.id, release.track_count))
        .collect())
}

async fn get_top(genre: Option<Genre>, token: &str) -> Result<TopPage> {
    let is_general = genre.is_none();
    let (path, meta) = match genre {
        Some(genre) => (
            format!("{API_URL}{GENRES_PATH}{}{API_TOP_PATH}", genre.id),
            Meta::new(
                Some(genre.name),
                format!("{BEATPORT_URL}{}{TOP_PATH}", genre.url),
            ),
        ),
        None => (
            format!("{API_URL}{TRACKS_PATH}{API_TOP_PATH}"),
            Meta::new(None, format!("{BEATPORT_URL}{TOP_PATH}")),
        ),
    };
    let url = format!("{path}?per_page={PER_PAGE}");
    let json = get(&url, token).await?;
    let release_track_counts = match is_general {
        true => HashMap::new(),
        false => match get_release_track_counts(&json, token).await {
            Ok(release_track_counts) => release_track_counts,
            Err(error) => {
                eprintln!("Skipping release sizes: {error}");
                HashMap::new()
            }
        },
    };

    Ok(TopPage {
        meta,
        json,
        release_track_counts,
    })
}

pub async fn get_general_top(token: Arc<str>) -> Result<TopPage> {
    get_top(None, &token).await
}

pub async fn get_genre_top(genre: Genre, token: Arc<str>) -> Result<TopPage> {
    get_top(Some(genre), &token).await
}
