use crate::camelot_traktor;
use crate::key::Key;
use crate::markdown;
use crate::question_factory;
use crate::share::Share;
use crate::stats::{Standard, StandardItem, Stats, StatsVec};
use anyhow::Result;
use chrono::{DateTime, SecondsFormat, Utc};
use serde::Serialize;
use serde_json::{json, to_string};
use std::fmt::{Display, Write};
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use tera::{Context, Kwargs, State, Tera, TeraResult};

const TEMPLATE_PATH: &str = "templates/**/*.html";
const STATIC_PATH: &str = "static";
const BUILD_PATH: &str = "build";
const HISTORY_PATH: &str = "history";
const STYLE_PATH: &str = "css/style.css";
const SCRIPT_PATH: &str = "js/main.js";
const FONT_PATH: &str = "fonts/source-sans-3-roman-latin.woff2";
const ITALIC_FONT_PATH: &str = "fonts/source-sans-3-italic-latin.woff2";
const INDEX_TEMPLATE_NAME: &str = "index.html";
const GENRE_TEMPLATE_NAME: &str = "genre.html";
const NOT_FOUND_TEMPLATE_NAME: &str = "404.html";
const INDEX_NAME: &str = "index.html";
const NOT_FOUND_NAME: &str = "404.html";
const SITEMAP_NAME: &str = "sitemap.xml";
const JSON_NAME: &str = "latest.json";
const SITE_NAME: &str = "WhatBPM";
const SITE_URL: &str = "https://sergree.github.io/whatbpm/";
const REPO_URL: &str = "https://github.com/sergree/whatbpm";
const FAQ_URL: &str = "https://github.com/sergree/whatbpm/wiki/FAQ";
const DEVELOPERS_URL: &str = "https://github.com/sergree/whatbpm/wiki/For-Developers";
const AUTHOR_NAME: &str = "Sergree";
const AUTHOR_URL: &str = "https://github.com/sergree";
const MATCHERING_URL: &str = "https://sergree.github.io/matchering/";
const SUPPORT_URL: &str = "https://t.me/tribute/app?startapp=de85";
const SCHEMA_URL: &str = "https://schema.org";
const HOME_TITLE: &str = "WhatBPM: Today's Trending Values for EDM Production";
const HOME_DESCRIPTION: &str = "Get the best relevant BPM, key, root note, track length values for your EDM production. Start making your music more in-demand by labels and DJs today. 🎉";
const NOT_FOUND_TITLE: &str = "Page not found – WhatBPM";
const GENERAL_SLUG: &str = "general";
const GENERAL_NAME: &str = "General";
const BPM_KIND: Kind = Kind {
    id: "bpm",
    label: "BPM",
    emoji: "💓",
    unit: "BPM",
    rest_label: "tempo",
    shown: 6,
};
const ROOT_NOTE_KIND: Kind = Kind {
    id: "root-note",
    label: "Root Note",
    emoji: "🎵",
    unit: "",
    rest_label: "root note",
    shown: 12,
};
const KEY_KIND: Kind = Kind {
    id: "key",
    label: "Key",
    emoji: "🎼",
    unit: "",
    rest_label: "key",
    shown: 6,
};
const LABEL_KIND: Kind = Kind {
    id: "label",
    label: "Label",
    emoji: "🏷️",
    unit: "",
    rest_label: "label",
    shown: 10,
};
const GENRE_KIND: Kind = Kind {
    id: "genre",
    label: "Genre",
    emoji: "🏠",
    unit: "",
    rest_label: "",
    shown: 3,
};
const SUB_GENRE_KIND: Kind = Kind {
    id: "sub-genre",
    label: "Sub-genre",
    emoji: "🌿",
    unit: "",
    rest_label: "sub-genre",
    shown: 6,
};
const RELEASE_SIZE_KIND: Kind = Kind {
    id: "release-size",
    label: "Release Size",
    emoji: "💿",
    unit: "",
    rest_label: "release size",
    shown: 6,
};
const DURATION_ID: &str = "length";
const DURATION_LABEL: &str = "Average Duration";
const DURATION_EMOJI: &str = "⏲️";
const FILTER_HUMAN_DT: &str = "human_datetime";
const PATTERN_HUMAN_DT: &str = "%b %-d, %Y";
const FILTER_FIELD_DT: &str = "field_datetime";
const PATTERN_FIELD_DT: &str = "%+";
const PATTERN_HISTORY_NAME: &str = "%F.json";
const PATTERN_SITEMAP_DATE: &str = "%F";
const FILTER_WELCOME: &str = "welcome";
const WELCOME_MARKDOWN_PATH: &str = "WELCOME.md";
const FUNCTION_HUMAN_QUESTION: &str = "human_question";
const SITEMAP_HEADER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n";
const SITEMAP_FOOTER: &str = "</urlset>\n";
const HASH_LENGTH: usize = 8;
const PERCENT: usize = 100;
const MIN_TOTAL: usize = 1;

#[derive(Serialize)]
struct Site {
    url: &'static str,
    name: &'static str,
    repo_url: &'static str,
    faq_url: &'static str,
    developers_url: &'static str,
    author_name: &'static str,
    author_url: &'static str,
    matchering_url: &'static str,
    support_url: &'static str,
    style_url: String,
    script_url: String,
    font_url: String,
    italic_font_url: String,
}

impl Site {
    fn get() -> Result<Self> {
        Ok(Self {
            url: SITE_URL,
            name: SITE_NAME,
            repo_url: REPO_URL,
            faq_url: FAQ_URL,
            developers_url: DEVELOPERS_URL,
            author_name: AUTHOR_NAME,
            author_url: AUTHOR_URL,
            matchering_url: MATCHERING_URL,
            support_url: SUPPORT_URL,
            style_url: get_asset_url(STYLE_PATH)?,
            script_url: get_asset_url(SCRIPT_PATH)?,
            font_url: format!("{SITE_URL}{FONT_PATH}"),
            italic_font_url: format!("{SITE_URL}{ITALIC_FONT_PATH}"),
        })
    }
}

#[derive(Serialize)]
struct Item {
    value: String,
    extra: Option<&'static str>,
    rank: usize,
    count: usize,
    percent: usize,
    relative: usize,
}

struct Kind {
    id: &'static str,
    label: &'static str,
    emoji: &'static str,
    unit: &'static str,
    rest_label: &'static str,
    shown: usize,
}

#[derive(Serialize)]
struct Stat {
    id: &'static str,
    label: &'static str,
    emoji: &'static str,
    unit: &'static str,
    rest_label: &'static str,
    shown: usize,
    rest_percent: usize,
    rest_count: usize,
    items: Vec<Item>,
    share: Share,
    note: Option<String>,
}

#[derive(Serialize)]
struct Duration {
    id: &'static str,
    label: &'static str,
    emoji: &'static str,
    value: String,
    bars: u16,
    bpm: u16,
    share: Share,
}

#[derive(Serialize)]
struct Values {
    bpm: Stat,
    root_note: Stat,
    key: Stat,
    label: Stat,
    genre: Option<Stat>,
    release_size: Option<Stat>,
    sub_genre: Option<Stat>,
    duration: Duration,
}

#[derive(Serialize)]
struct Block {
    name: String,
    slug: String,
    url: String,
    based_on: String,
    is_general: bool,
    title: Option<String>,
    description: Option<String>,
    values: Values,
}

#[derive(Serialize)]
struct Page<'a> {
    site: &'a Site,
    title: String,
    description: Option<String>,
    canonical: String,
    json_ld: String,
    is_home: bool,
    updated_at: Option<i64>,
    blocks: &'a [Block],
    today: Option<&'a Block>,
    page: Option<&'a Block>,
    previous: Option<&'a Block>,
    next: Option<&'a Block>,
}

impl<'a> Page<'a> {
    fn new(site: &'a Site) -> Self {
        Self {
            site,
            title: String::new(),
            description: None,
            canonical: String::new(),
            json_ld: String::new(),
            is_home: false,
            updated_at: None,
            blocks: &[],
            today: None,
            page: None,
            previous: None,
            next: None,
        }
    }
}

fn get_tera() -> TeraResult<Tera> {
    let mut tera = Tera::new();
    tera.register_filter(FILTER_HUMAN_DT, human_datetime);
    tera.register_filter(FILTER_FIELD_DT, field_datetime);
    tera.register_filter(FILTER_WELCOME, render_welcome_markdown);
    tera.register_function(FUNCTION_HUMAN_QUESTION, human_question);
    tera.load_from_glob(TEMPLATE_PATH)?;

    Ok(tera)
}

fn format_datetime(timestamp: i64, pattern: &str) -> String {
    // We know that this datetime is good because we generated it ourselves
    DateTime::<Utc>::from_timestamp(timestamp, 0)
        .unwrap()
        .format(pattern)
        .to_string()
}

fn human_datetime(timestamp: i64, _: Kwargs, _: &State) -> String {
    format_datetime(timestamp, PATTERN_HUMAN_DT)
}

fn field_datetime(timestamp: i64, _: Kwargs, _: &State) -> String {
    format_datetime(timestamp, PATTERN_FIELD_DT)
}

fn render_welcome_markdown(video_html: String, _: Kwargs, _: &State) -> String {
    markdown::render(WELCOME_MARKDOWN_PATH, &video_html)
}

fn human_question(kwargs: Kwargs, _: &State) -> TeraResult<String> {
    let entity: &str = kwargs.must_get("entity")?;
    let genre: &str = kwargs.must_get("genre")?;

    Ok(question_factory::generate(entity, genre))
}

fn get_slug(value: &str) -> String {
    value
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn get_asset_url(path: &str) -> Result<String> {
    let content = fs::read(Path::new(STATIC_PATH).join(path))?;
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    let hash = format!("{:016x}", hasher.finish());

    Ok(format!("{SITE_URL}{path}?v={}", &hash[..HASH_LENGTH]))
}

fn get_key_extra(key: &Key) -> Option<&'static str> {
    Some(camelot_traktor::get_key_extra_info(&key.to_string()))
}

fn get_rest(items: &[Item], shown: usize) -> (usize, usize) {
    let shown = shown.min(items.len());
    let rest_percent = PERCENT
        - items[..shown]
            .iter()
            .map(|item| item.percent)
            .sum::<usize>();

    (rest_percent, items.len() - shown)
}

fn get_stat<T: Display>(
    kind: &Kind,
    items: &[StandardItem<T>],
    total: usize,
    genre: &str,
    share_url: &impl Fn(&str) -> String,
    get_extra: impl Fn(&T) -> Option<&'static str>,
) -> Stat {
    let top = items.first().map_or(1, |item| item.weighted_count.count);
    let items = items
        .iter()
        .enumerate()
        .map(|(index, item)| Item {
            value: item.value.to_string(),
            extra: get_extra(&item.value),
            rank: index + 1,
            count: item.weighted_count.count,
            percent: item.weighted_count.count * PERCENT / total,
            relative: item.weighted_count.count * PERCENT / top,
        })
        .collect::<Vec<_>>();
    let (rest_percent, rest_count) = get_rest(&items, kind.shown);

    Stat {
        id: kind.id,
        label: kind.label,
        emoji: kind.emoji,
        unit: kind.unit,
        rest_label: kind.rest_label,
        shown: kind.shown,
        rest_percent,
        rest_count,
        items,
        share: Share::new(kind.label, genre, share_url(kind.id)),
        note: None,
    }
}

fn get_release_size(
    items: &[StandardItem<usize>],
    total: usize,
    genre: &str,
    share_url: &impl Fn(&str) -> String,
) -> Stat {
    let items = items
        .iter()
        .map(|item| StandardItem {
            value: match item.value {
                1 => "1 track".to_string(),
                track_count => format!("{track_count} tracks"),
            },
            weighted_count: item.weighted_count,
        })
        .collect::<Vec<_>>();

    get_stat(&RELEASE_SIZE_KIND, &items, total, genre, share_url, |_| {
        None
    })
}

fn get_sub_genre(
    items: &[StandardItem<String>],
    total: usize,
    genre: &str,
    share_url: &impl Fn(&str) -> String,
) -> Stat {
    let mut stat = get_stat(&SUB_GENRE_KIND, items, total, genre, share_url, |_| None);
    let shown = stat.shown.min(stat.items.len());
    let other: usize = stat.items[shown..].iter().map(|item| item.percent).sum();
    let mut note = String::new();

    if stat.rest_count > 0 {
        let _ = write!(
            note,
            "{} other {} {} {other}%. ",
            stat.rest_count,
            if stat.rest_count > 1 {
                format!("{}s", stat.rest_label)
            } else {
                stat.rest_label.to_string()
            },
            if stat.rest_count > 1 {
                "make up"
            } else {
                "makes up"
            }
        );
    }
    let _ = write!(
        note,
        "Tracks without a sub-genre make up {}",
        if stat.items.is_empty() {
            format!("{PERCENT}% of the chart")
        } else {
            format!("the remaining {}%", stat.rest_percent - other)
        }
    );
    stat.note = Some(note);

    stat
}

fn get_duration(standard: &Standard, genre: &str, share_url: &impl Fn(&str) -> String) -> Duration {
    let seconds = (standard.average_duration.num_milliseconds() as f64 / 1000.0).round() as i64;

    Duration {
        id: DURATION_ID,
        label: DURATION_LABEL,
        emoji: DURATION_EMOJI,
        value: format!("{}:{:02}", seconds / 60, seconds % 60),
        bars: standard.average_bar_count.count,
        bpm: standard.average_bar_count.bpm,
        share: Share::new(DURATION_LABEL, genre, share_url(DURATION_ID)),
    }
}

fn get_block(stats: &Stats) -> Block {
    let is_general = stats.meta.common_genre.is_none();
    let name = stats
        .meta
        .common_genre
        .clone()
        .unwrap_or_else(|| GENERAL_NAME.to_string());
    let slug = get_slug(&name);
    let standard = &stats.standard;
    let total = standard
        .bpm
        .iter()
        .map(|item| item.weighted_count.count)
        .sum::<usize>()
        .max(MIN_TOTAL);
    let (base, prefix) = match is_general {
        true => (SITE_URL.to_string(), format!("{GENERAL_SLUG}-")),
        false => (format!("{SITE_URL}{slug}/"), String::new()),
    };
    let share_url = |id: &str| format!("{base}#{prefix}{id}");
    let values = Values {
        bpm: get_stat(&BPM_KIND, &standard.bpm, total, &name, &share_url, |_| None),
        root_note: get_stat(
            &ROOT_NOTE_KIND,
            &standard.root_note,
            total,
            &name,
            &share_url,
            |_| None,
        ),
        key: get_stat(
            &KEY_KIND,
            &standard.key,
            total,
            &name,
            &share_url,
            get_key_extra,
        ),
        label: get_stat(
            &LABEL_KIND,
            &standard.label,
            total,
            &name,
            &share_url,
            |_| None,
        ),
        genre: standard
            .genre
            .as_ref()
            .map(|items| get_stat(&GENRE_KIND, items, total, &name, &share_url, |_| None)),
        release_size: match is_general {
            true => None,
            false => standard.release_size.as_deref().map(|items| {
                let total = items
                    .iter()
                    .map(|item| item.weighted_count.count)
                    .sum::<usize>()
                    .max(MIN_TOTAL);

                get_release_size(items, total, &name, &share_url)
            }),
        },
        sub_genre: match is_general {
            true => None,
            false => Some(get_sub_genre(
                standard.sub_genre.as_deref().unwrap_or(&[]),
                total,
                &name,
                &share_url,
            )),
        },
        duration: get_duration(standard, &name, &share_url),
    };
    let url = match is_general {
        true => format!("{base}#{GENERAL_SLUG}"),
        false => base.clone(),
    };
    let (title, description) = match is_general {
        true => (None, None),
        false => (
            Some(format!("{name} BPM, Key and Length – WhatBPM")),
            values
                .bpm
                .items
                .first()
                .zip(values.key.items.first())
                .map(|(bpm, key)| {
                    format!(
                        "{name} today: the most common tempo is {} BPM ({}% of its Beatport Top 100), the top key is {}, and the average track length is {}. Updated daily.",
                        bpm.value,
                        bpm.percent,
                        key.value,
                        values.duration.value
                    )
                }),
        ),
    };

    Block {
        name,
        slug,
        url,
        based_on: stats.meta.based_on.clone(),
        is_general,
        title,
        description,
        values,
    }
}

fn get_home_json_ld() -> String {
    json!({
        "@context": SCHEMA_URL,
        "@graph": [
            {
                "@type": "WebSite",
                "@id": format!("{SITE_URL}#website"),
                "url": SITE_URL,
                "name": SITE_NAME,
                "description": HOME_DESCRIPTION,
                "inLanguage": "en",
                "publisher": { "@id": format!("{SITE_URL}#author") },
            },
            {
                "@type": "Person",
                "@id": format!("{SITE_URL}#author"),
                "name": AUTHOR_NAME,
                "url": AUTHOR_URL,
            },
        ],
    })
    .to_string()
    .replace('<', "\\u003c")
}

fn get_genre_json_ld(block: &Block, updated_at: DateTime<Utc>) -> String {
    json!({
        "@context": SCHEMA_URL,
        "@type": "WebPage",
        "@id": format!("{}#webpage", block.url),
        "url": block.url,
        "name": block.title,
        "description": block.description,
        "dateModified": updated_at.to_rfc3339_opts(SecondsFormat::Secs, true),
        "inLanguage": "en",
        "isPartOf": { "@id": format!("{SITE_URL}#website") },
    })
    .to_string()
    .replace('<', "\\u003c")
}

fn get_sitemap(blocks: &[Block], updated_at: DateTime<Utc>) -> String {
    let lastmod = updated_at.format(PATTERN_SITEMAP_DATE);
    let mut sitemap = String::from(SITEMAP_HEADER);
    let _ = writeln!(
        sitemap,
        "<url><loc>{url}</loc><lastmod>{lastmod}</lastmod></url>",
        url = SITE_URL,
        lastmod = lastmod
    );

    for block in blocks.iter().filter(|block| !block.is_general) {
        let _ = writeln!(
            sitemap,
            "<url><loc>{url}</loc><lastmod>{lastmod}</lastmod></url>",
            url = block.url,
            lastmod = lastmod
        );
    }
    sitemap.push_str(SITEMAP_FOOTER);

    sitemap
}

fn build_path(file_name: &str) -> PathBuf {
    Path::new(BUILD_PATH).join(file_name)
}

fn write(tera: &Tera, template_name: &str, file_name: &str, page: &Page) -> Result<()> {
    let path = build_path(file_name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        path,
        tera.render(template_name, &Context::from_serialize(page)?)?,
    )?;

    Ok(())
}

/// Credits to https://nick.groenen.me/notes/recursively-copy-files-in-rust/
fn copy_recursively(source: impl AsRef<Path>, destination: impl AsRef<Path>) -> Result<()> {
    fs::create_dir_all(&destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let destination = destination.as_ref().join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_recursively(entry.path(), destination)?;
        } else {
            fs::copy(entry.path(), destination)?;
        }
    }

    Ok(())
}

pub fn build(stats_vec: StatsVec) -> Result<()> {
    fs::create_dir_all(BUILD_PATH)?;

    let tera = get_tera()?;
    let site = Site::get()?;
    let blocks: Vec<_> = stats_vec.stats.iter().map(get_block).collect();
    let updated_at = stats_vec.updated_at;

    let home = Page {
        title: HOME_TITLE.to_string(),
        description: Some(HOME_DESCRIPTION.to_string()),
        canonical: SITE_URL.to_string(),
        json_ld: get_home_json_ld(),
        is_home: true,
        updated_at: Some(updated_at.timestamp()),
        blocks: &blocks,
        today: blocks.first().filter(|block| block.is_general),
        ..Page::new(&site)
    };
    write(&tera, INDEX_TEMPLATE_NAME, INDEX_NAME, &home)?;

    for (index, block) in blocks.iter().enumerate().skip(1) {
        let genre = Page {
            title: block.title.clone().unwrap_or_default(),
            description: block.description.clone(),
            canonical: block.url.clone(),
            json_ld: get_genre_json_ld(block, updated_at),
            updated_at: Some(updated_at.timestamp()),
            blocks: &blocks,
            page: Some(block),
            previous: blocks.get(index - 1).filter(|block| !block.is_general),
            next: blocks.get(index + 1),
            ..Page::new(&site)
        };
        write(
            &tera,
            GENRE_TEMPLATE_NAME,
            &format!("{}/{}", block.slug, INDEX_NAME),
            &genre,
        )?;
    }

    let not_found = Page {
        title: NOT_FOUND_TITLE.to_string(),
        ..Page::new(&site)
    };
    write(&tera, NOT_FOUND_TEMPLATE_NAME, NOT_FOUND_NAME, &not_found)?;

    fs::write(build_path(SITEMAP_NAME), get_sitemap(&blocks, updated_at))?;

    let latest_path = build_path(JSON_NAME);
    fs::write(&latest_path, to_string(&stats_vec)?)?;

    let history_path = build_path(HISTORY_PATH);
    fs::create_dir_all(&history_path)?;
    let history_file_name = updated_at.format(PATTERN_HISTORY_NAME).to_string();
    fs::copy(&latest_path, history_path.join(history_file_name))?;

    copy_recursively(STATIC_PATH, BUILD_PATH)
}

#[cfg(test)]
mod tests {
    use super::{Stat, get_release_size, get_sub_genre};
    use crate::stats::{StandardItem, WeightedCount};

    fn get_items<T>(values: Vec<T>, counts: &[usize]) -> Vec<StandardItem<T>> {
        values
            .into_iter()
            .zip(counts)
            .map(|(value, count)| StandardItem {
                value,
                weighted_count: WeightedCount {
                    score: *count as f32,
                    count: *count,
                },
            })
            .collect()
    }

    fn get_sub_genre_stat(counts: &[usize]) -> Stat {
        let names = counts
            .iter()
            .enumerate()
            .map(|(index, _)| format!("Sub-genre {index}"))
            .collect();

        get_sub_genre(&get_items(names, counts), 100, "Psy-Trance", &|id| {
            id.to_string()
        })
    }

    #[test]
    fn test_sub_genre_note() {
        assert_eq!(
            get_sub_genre_stat(&[8, 5, 4, 2]).note.as_deref(),
            Some("Tracks without a sub-genre make up the remaining 81%")
        );
        assert_eq!(
            get_sub_genre_stat(&[10, 8, 6, 4, 3, 2, 1, 1])
                .note
                .as_deref(),
            Some(
                "2 other sub-genres make up 2%. Tracks without a sub-genre make up the remaining 65%"
            )
        );
        assert_eq!(
            get_sub_genre_stat(&[10, 8, 6, 4, 3, 2, 1]).note.as_deref(),
            Some(
                "1 other sub-genre makes up 1%. Tracks without a sub-genre make up the remaining 66%"
            )
        );
        assert_eq!(
            get_sub_genre_stat(&[10]).note.as_deref(),
            Some("Tracks without a sub-genre make up the remaining 90%")
        );
    }

    #[test]
    fn test_sub_genre_empty() {
        let stat = get_sub_genre_stat(&[]);

        assert!(stat.items.is_empty());
        assert_eq!(
            stat.note.as_deref(),
            Some("Tracks without a sub-genre make up 100% of the chart")
        );
    }

    #[test]
    fn test_release_size() {
        let stat = get_release_size(
            &get_items(vec![1, 2, 4, 9, 15, 3], &[78, 7, 6, 5, 3, 1]),
            100,
            "Psy-Trance",
            &|id| id.to_string(),
        );
        let items: Vec<_> = stat
            .items
            .iter()
            .map(|item| (item.value.as_str(), item.percent))
            .collect();

        assert_eq!(stat.label, "Release Size");
        assert_eq!(
            items,
            [
                ("1 track", 78),
                ("2 tracks", 7),
                ("4 tracks", 6),
                ("9 tracks", 5),
                ("15 tracks", 3),
                ("3 tracks", 1),
            ]
        );
    }
}
