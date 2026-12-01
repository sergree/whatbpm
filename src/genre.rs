use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;

const RESULTS_FIELD: &str = "results";
const GENRE_PATH: &str = "/genre";
const IGNORED_GENRES: &[&str] = &["DJ Tools / Acapellas"];

#[derive(Deserialize)]
struct ApiGenre {
    id: u64,
    name: String,
    slug: String,
}

pub struct Genre {
    pub name: String,
    pub id: u64,
    pub url: String,
}

pub fn get_genres(json: &Value) -> Vec<Genre> {
    let mut unique_names: HashSet<String> = HashSet::new();
    let mut genres = vec![];

    for value in json[RESULTS_FIELD].as_array().into_iter().flatten() {
        let Ok(api_genre) = ApiGenre::deserialize(value) else {
            continue;
        };
        let ApiGenre { id, name, slug } = api_genre;
        if IGNORED_GENRES.contains(&name.as_str()) || !unique_names.insert(name.clone()) {
            continue;
        }
        genres.push(Genre {
            name,
            id,
            url: format!("{GENRE_PATH}/{slug}/{id}"),
        })
    }

    genres
}
