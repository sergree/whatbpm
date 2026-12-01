mod camelot_traktor;
mod genre;
mod key;
mod markdown;
mod question_factory;
mod score;
mod share;
mod stats;
mod track;
mod view;
mod web;

use crate::stats::StatsVec;
use crate::track::TopTrackVec;
use crate::web::TopPage;
use anyhow::Result;

const SNAPSHOT_ENV: &str = "WHATBPM_SNAPSHOT";

#[tokio::main]
async fn main() -> Result<()> {
    let stats_vec = match std::env::var(SNAPSHOT_ENV) {
        Ok(path) => get_snapshot(&path)?,
        Err(_) => get_stats().await?,
    };

    view::build(stats_vec)?;

    Ok(())
}

async fn get_stats() -> Result<StatsVec> {
    let top_pages = load_pages().await?;

    let top_track_vecs = top_pages
        .into_iter()
        .map(TopTrackVec::try_from)
        .collect::<Result<Vec<_>>>()?;

    Ok(StatsVec::from(top_track_vecs))
}

fn get_snapshot(path: &str) -> Result<StatsVec> {
    Ok(serde_json::from_str(&std::fs::read_to_string(path)?)?)
}

async fn load_pages() -> Result<Vec<TopPage>> {
    let token = web::get_token().await?;

    let general_top_page_handle = tokio::spawn(web::get_general_top(token.clone()));
    let genres = web::get_genres(token.clone()).await?;

    let genre_top_page_handles: Vec<_> = genres
        .into_iter()
        .map(|g| tokio::spawn(web::get_genre_top(g, token.clone())))
        .collect();

    let mut top_pages = Vec::with_capacity(genre_top_page_handles.len() + 1);
    top_pages.push(general_top_page_handle.await??);
    for handle in genre_top_page_handles {
        top_pages.push(handle.await??);
    }

    Ok(top_pages)
}
