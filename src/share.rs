use serde::Serialize;

const TITLE: &str = "Check out WhatBPM!";
const GENERAL_GENRE: &str = "General";
const GENERAL_HASHTAG_GENRE: &str = "Electronic Dance Music";
const DURATION_ENTITY: &str = "Average Duration";
const RELEASE_SIZE_ENTITY: &str = "Release Size";
const GENRE_ENTITIES: [&str; 3] = ["Genre", "Label", "Sub-genre"];
const HASHTAG_START: &str = "#whatbpm";
const HASHTAG_FINISH: [&str; 3] = ["#edm", "#dj", "#producer"];
const HASHTAG_RULES: &[(&str, &str)] = &[
    ("140 deep dubstep", "deepdubstep dubstep"),
    ("afro house", "afrohouse house"),
    ("bass club", "bassclub"),
    ("bass house", "basshouse house"),
    ("uk bass", "ukbass"),
    ("electro pop", "electropop"),
    ("electro classic detroit modern", "electro detroitelectro"),
    ("deep house", "deephouse house"),
    ("drum bass", "dnb drumandbass"),
    ("funky house", "funkyhouse house"),
    ("hard dance", "harddance hardstyle"),
    ("hard techno", "hardtechno techno"),
    ("indie dance", "indiedance dance"),
    ("jackin house", "jackinhouse house"),
    (
        "melodic house techno",
        "melodichouse melodictechno techno house",
    ),
    ("deep tech", "deeptech"),
    ("nu disco", "nudisco disco"),
    ("organic house", "organichouse house"),
    ("progressive house", "progressivehouse progressive house"),
    ("psy trance", "psytrance trance"),
    ("tech house", "techhouse techno house"),
    ("peak time", "peaktime"),
    ("driving techno", "drivingtechno techno"),
    ("raw techno", "rawtechno techno"),
    ("deep techno", "deeptechno techno"),
    ("hypnotic techno", "hypnotictechno techno"),
    ("trance", "trance progressive"),
    ("trap wave", "trap trapwave"),
    ("uk garage bassline", "ukgarage ukg ukbassline"),
    ("house", "housemusic"),
    ("electronic", "rave"),
    ("music", ""),
];

#[derive(Serialize)]
pub struct Share {
    pub title: &'static str,
    pub text: String,
    pub url: String,
}

impl Share {
    pub fn new(entity: &str, genre: &str, url: impl Into<String>) -> Self {
        let genre = match genre == GENERAL_GENRE {
            true => GENERAL_HASHTAG_GENRE,
            false => genre,
        };
        let text = match entity {
            DURATION_ENTITY | RELEASE_SIZE_ENTITY => format!("{genre} {entity}"),
            entity if GENRE_ENTITIES.contains(&entity) => format!("Best {genre} {entity}"),
            _ => format!("Best {entity} for {genre}"),
        };

        Self {
            title: TITLE,
            text: add_hashtags(&text, genre),
            url: url.into(),
        }
    }
}

fn add_hashtags(text: &str, genre: &str) -> String {
    let mut hashtags = vec![HASHTAG_START.to_string()];
    hashtags.extend(get_genre_hashtags(genre));
    hashtags.extend(HASHTAG_FINISH.iter().map(|hashtag| hashtag.to_string()));

    let mut unique = vec![];
    for hashtag in hashtags {
        if !unique.contains(&hashtag) {
            unique.push(hashtag);
        }
    }

    format!("{text} {}", unique.join(" "))
}

fn get_genre_hashtags(genre: &str) -> Vec<String> {
    let mut words: Vec<String> = genre
        .to_lowercase()
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|word| !word.is_empty())
        .map(String::from)
        .collect();

    for &(from, to) in HASHTAG_RULES {
        words = replace_rule(words, from, to);
    }

    words
        .into_iter()
        .filter(|word| word.chars().any(|c| c.is_ascii_lowercase()))
        .map(|word| format!("#{word}"))
        .collect()
}

fn replace_rule(words: Vec<String>, from: &str, to: &str) -> Vec<String> {
    let from: Vec<&str> = from.split(' ').collect();

    if !from
        .iter()
        .all(|word| words.iter().any(|other| other == word))
    {
        return words;
    }

    let mut words: Vec<String> = words
        .into_iter()
        .filter(|word| !from.contains(&word.as_str()))
        .collect();
    words.extend(to.split(' ').map(String::from));

    words
}

#[cfg(test)]
mod tests {
    use super::{Share, get_genre_hashtags};

    #[test]
    fn test_hashtags() {
        assert_eq!(
            get_genre_hashtags("Techno (Peak Time / Driving)"),
            ["#peaktime", "#drivingtechno", "#techno"]
        );
        assert_eq!(get_genre_hashtags("Drum & Bass"), ["#dnb", "#drumandbass"]);
        assert_eq!(
            get_genre_hashtags("Electronic Dance Music"),
            ["#dance", "#rave"]
        );
    }

    #[test]
    fn test_share_text() {
        let share = Share::new("BPM", "General", "https://example.com");
        assert_eq!(
            share.text,
            "Best BPM for Electronic Dance Music #whatbpm #dance #rave #edm #dj #producer"
        );

        let share = Share::new("Label", "Trance (Main Floor)", "https://example.com");
        assert_eq!(
            share.text,
            "Best Trance (Main Floor) Label #whatbpm #main #floor #trance #progressive #edm #dj #producer"
        );

        let share = Share::new("Average Duration", "House", "https://example.com");
        assert_eq!(
            share.text,
            "House Average Duration #whatbpm #housemusic #edm #dj #producer"
        );

        let share = Share::new("Sub-genre", "Psy-Trance", "https://example.com");
        assert_eq!(
            share.text,
            "Best Psy-Trance Sub-genre #whatbpm #psytrance #trance #progressive #edm #dj #producer"
        );

        let share = Share::new("Release Size", "Psy-Trance", "https://example.com");
        assert_eq!(
            share.text,
            "Psy-Trance Release Size #whatbpm #psytrance #trance #progressive #edm #dj #producer"
        );
    }
}
