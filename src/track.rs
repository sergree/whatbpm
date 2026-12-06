use crate::key::{Key, RootNote, Scale};
use crate::stats::Meta;
use crate::web::TopPage;
use anyhow::{Result, anyhow};
use chrono::TimeDelta;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::str::FromStr;

const RESULTS_FIELD: &str = "results";

#[derive(Debug)]
pub struct Track {
    pub bpm: u16,
    pub key: Key,
    pub label: String,
    pub duration: TimeDelta,
    pub specific_genre: Option<String>,
    pub sub_genre: Option<String>,
    pub release_id: u64,
    pub release_track_count: Option<usize>,
}

#[derive(Deserialize)]
struct ApiTrack {
    bpm: u16,
    key: ApiKey,
    release: ApiRelease,
    length_ms: i64,
    genre: Option<ApiNamed>,
    sub_genre: Option<ApiNamed>,
}

#[derive(Deserialize)]
struct ApiKey {
    letter: String,
    is_sharp: bool,
    is_flat: bool,
    chord_type: ApiNamed,
}

#[derive(Deserialize)]
struct ApiRelease {
    id: u64,
    label: ApiNamed,
}

#[derive(Deserialize)]
struct ApiNamed {
    name: String,
}

fn get_track(
    value: &Value,
    fill_genre: bool,
    release_track_counts: &HashMap<u64, usize>,
) -> Result<Track> {
    let ApiTrack {
        bpm,
        key,
        release,
        length_ms,
        genre,
        sub_genre,
    } = ApiTrack::deserialize(value)?;
    let (specific_genre, sub_genre) = match fill_genre {
        true => (
            Some(genre.ok_or_else(|| anyhow!("Missing genre"))?.name),
            None,
        ),
        false => (None, sub_genre.map(|sub_genre| sub_genre.name)),
    };

    Ok(Track {
        bpm,
        key: get_key(key)?,
        label: release.label.name,
        duration: TimeDelta::milliseconds(length_ms),
        specific_genre,
        sub_genre,
        release_id: release.id,
        release_track_count: release_track_counts.get(&release.id).copied(),
    })
}

fn get_key(key: ApiKey) -> Result<Key> {
    let accidental = match (key.is_sharp, key.is_flat) {
        (true, _) => "♯",
        (false, true) => "♭",
        (false, false) => "",
    };
    let scale = match key.chord_type.name.as_str() {
        "Minor" => Scale::Minor,
        "Major" => Scale::Major,
        _ => return Err(anyhow!("Invalid chord type name")),
    };
    let root_note = RootNote::from_str(&format!("{}{accidental}", key.letter))?;

    Ok(Key { root_note, scale })
}

pub struct TopTrackVec {
    pub meta: Meta,
    pub tracks: Vec<Track>,
}

impl TryFrom<TopPage> for TopTrackVec {
    type Error = anyhow::Error;

    fn try_from(top_page: TopPage) -> Result<Self> {
        let fill_genre = top_page.meta.common_genre.is_none();

        Ok(Self {
            meta: top_page.meta,
            tracks: top_page
                .json
                .get(RESULTS_FIELD)
                .ok_or_else(|| anyhow!("Missing results"))?
                .as_array()
                .ok_or_else(|| anyhow!("Invalid results"))?
                .iter()
                .filter_map(|value| {
                    get_track(value, fill_genre, &top_page.release_track_counts).ok()
                })
                .collect(),
        })
    }
}
