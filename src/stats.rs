use crate::key::{Key, RootNote};
use crate::score::get_score;
use crate::track::{TopTrackVec, Track};
use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use serde_with::{DurationSeconds, TimestampSeconds, serde_as};
use std::collections::{BTreeMap, HashMap, HashSet};

const LOWEST_BPM: u16 = 91;
const HIGHEST_BPM: u16 = LOWEST_BPM * 2;

#[serde_as]
#[derive(Deserialize, Serialize, Debug)]
pub struct Meta {
    pub common_genre: Option<String>,
    #[serde_as(as = "TimestampSeconds<i64>")]
    pub updated_at: DateTime<Utc>,
    pub based_on: String,
}

impl Meta {
    pub fn new(common_genre: Option<String>, based_on: String) -> Self {
        Self {
            common_genre,
            updated_at: Utc::now(),
            based_on,
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Copy, Default, Debug)]
pub struct AverageBarCount {
    pub count: u16,
    pub bpm: u16,
}

impl AverageBarCount {
    fn new(average_duration: TimeDelta, bpm: &[StandardItem<u16>]) -> Self {
        let seconds = average_duration.num_seconds() as f32;

        // We know it's not empty
        let first_top_bpm = bpm.first().unwrap().value;

        let count_precise = (seconds * (first_top_bpm as f32)) / 240_f32; // Divide by (60 seconds * 4 beats)
        let count = count_precise.round() as u16;

        Self {
            count,
            bpm: first_top_bpm,
        }
    }
}

#[derive(Deserialize, Serialize, PartialEq, PartialOrd, Clone, Copy, Default, Debug)]
pub struct WeightedCount {
    pub score: f32,
    pub count: usize,
}

impl WeightedCount {
    fn add_score(&mut self, score: f32) {
        self.score += score;
        self.count += 1;
    }
}

#[derive(Deserialize, Serialize, Debug)]
pub struct StandardItem<T> {
    pub value: T,
    pub weighted_count: WeightedCount,
}

#[serde_as]
#[derive(Deserialize, Serialize, Debug)]
pub struct Standard {
    pub bpm: Vec<StandardItem<u16>>,
    pub root_note: Vec<StandardItem<RootNote>>,
    pub key: Vec<StandardItem<Key>>,
    pub label: Vec<StandardItem<String>>,
    pub genre: Option<Vec<StandardItem<String>>>,
    pub sub_genre: Option<Vec<StandardItem<String>>>,
    pub release_size: Option<Vec<StandardItem<usize>>>,
    #[serde_as(as = "DurationSeconds<i64>")]
    pub average_duration: TimeDelta,
    pub average_bar_count: AverageBarCount,
}

fn get_normal_bpm(bpm: u16) -> u16 {
    if bpm < LOWEST_BPM {
        bpm * 2
    } else if bpm >= HIGHEST_BPM {
        bpm / 2
    } else {
        bpm
    }
}

impl From<Vec<Track>> for Standard {
    fn from(tracks: Vec<Track>) -> Self {
        let tracks_len = tracks.len() as i32;
        let mut bpm_hm: HashMap<u16, WeightedCount> = HashMap::new();
        let mut root_note_hm: HashMap<RootNote, WeightedCount> = HashMap::new();
        let mut key_hm: HashMap<Key, WeightedCount> = HashMap::new();
        let mut label_hm: HashMap<String, WeightedCount> = HashMap::new();
        let mut genre_hm: Option<HashMap<String, WeightedCount>> = None;
        let mut sub_genre_hm: Option<HashMap<String, WeightedCount>> = None;
        let mut release_size_hm: Option<HashMap<usize, WeightedCount>> = None;
        let mut seen_releases = HashSet::new();
        let mut average_duration = TimeDelta::zero();

        for (idx, track) in tracks.into_iter().enumerate() {
            let score = get_score(idx);
            let Track {
                bpm,
                key,
                label,
                duration,
                specific_genre,
                sub_genre,
                release_id,
                release_track_count,
            } = track;

            bpm_hm
                .entry(get_normal_bpm(bpm))
                .or_default()
                .add_score(score);
            root_note_hm
                .entry(key.root_note.clone())
                .or_default()
                .add_score(score);
            key_hm.entry(key).or_default().add_score(score);
            label_hm.entry(label).or_default().add_score(score);
            if let Some(genre) = specific_genre {
                genre_hm
                    .get_or_insert_with(HashMap::new)
                    .entry(genre)
                    .or_default()
                    .add_score(score);
            }
            if let Some(sub_genre) = sub_genre {
                sub_genre_hm
                    .get_or_insert_with(HashMap::new)
                    .entry(sub_genre)
                    .or_default()
                    .add_score(score);
            }
            if let Some(track_count) = release_track_count
                && seen_releases.insert(release_id)
            {
                release_size_hm
                    .get_or_insert_with(HashMap::new)
                    .entry(track_count)
                    .or_default()
                    .add_score(score);
            }
            average_duration += duration;
        }

        let mut standard = Self {
            bpm: into_items(bpm_hm),
            root_note: into_items(root_note_hm),
            key: into_items(key_hm),
            label: into_items(label_hm),
            genre: genre_hm.map(into_items),
            sub_genre: sub_genre_hm.map(into_items),
            release_size: release_size_hm.map(into_items),
            average_duration: average_duration / tracks_len,
            average_bar_count: AverageBarCount::default(), // We can't know it until we know the top BPM
        };

        standard.sort();
        standard.average_bar_count = AverageBarCount::new(standard.average_duration, &standard.bpm);

        standard
    }
}

fn into_items<T>(map: HashMap<T, WeightedCount>) -> Vec<StandardItem<T>> {
    map.into_iter()
        .map(|(value, weighted_count)| StandardItem {
            value,
            weighted_count,
        })
        .collect()
}

impl Standard {
    fn sort(&mut self) {
        sort_items(&mut self.bpm, |bpm| *bpm);
        sort_items(&mut self.root_note, |root_note| root_note.clone());
        sort_items(&mut self.key, |key| key.clone());
        sort_items(&mut self.label, |label| label.to_lowercase());
        if let Some(genre) = &mut self.genre {
            sort_items(genre, |genre| genre.to_lowercase());
        }
        if let Some(sub_genre) = &mut self.sub_genre {
            sort_items(sub_genre, |sub_genre| sub_genre.to_lowercase());
        }
        if let Some(release_size) = &mut self.release_size {
            sort_items(release_size, |track_count| *track_count);
        }
    }
}

fn sort_items<T, K: Ord>(items: &mut [StandardItem<T>], get_sort_key: impl Fn(&T) -> K) {
    items.sort_unstable_by_key(|item| get_sort_key(&item.value));
    items.sort_by(|a, b| b.weighted_count.partial_cmp(&a.weighted_count).unwrap());
}

#[derive(Deserialize, Serialize, Debug)]
pub struct FoldedItem<T> {
    pub count: usize,
    pub values: Vec<T>,
}

#[serde_as]
#[derive(Deserialize, Serialize, Debug)]
pub struct Folded {
    pub bpm: Vec<FoldedItem<u16>>,
    pub root_note: Vec<FoldedItem<RootNote>>,
    pub key: Vec<FoldedItem<Key>>,
    pub label: Vec<FoldedItem<String>>,
    pub genre: Option<Vec<FoldedItem<String>>>,
    pub sub_genre: Option<Vec<FoldedItem<String>>>,
    pub release_size: Option<Vec<FoldedItem<usize>>>,
    #[serde_as(as = "DurationSeconds<i64>")]
    pub average_duration: TimeDelta,
    pub average_bar_count: AverageBarCount,
}

impl From<&Standard> for Folded {
    fn from(standard: &Standard) -> Self {
        Self {
            bpm: fold_items(&standard.bpm),
            root_note: fold_items(&standard.root_note),
            key: fold_items(&standard.key),
            label: fold_items(&standard.label),
            genre: standard.genre.as_deref().map(fold_items),
            sub_genre: standard.sub_genre.as_deref().map(fold_items),
            release_size: standard.release_size.as_deref().map(fold_items),
            average_duration: standard.average_duration,
            average_bar_count: standard.average_bar_count,
        }
    }
}

fn fold_items<T: Clone>(items: &[StandardItem<T>]) -> Vec<FoldedItem<T>> {
    let mut folded: BTreeMap<usize, Vec<T>> = BTreeMap::new();
    for item in items {
        folded
            .entry(item.weighted_count.count)
            .or_default()
            .push(item.value.clone());
    }

    folded
        .into_iter()
        .rev()
        .map(|(count, values)| FoldedItem { count, values })
        .collect()
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Stats {
    pub meta: Meta,
    pub standard: Standard,
    pub folded: Folded,
}

impl From<TopTrackVec> for Stats {
    fn from(top_track_vec: TopTrackVec) -> Self {
        let TopTrackVec { meta, tracks } = top_track_vec;
        let standard = Standard::from(tracks);
        let folded = Folded::from(&standard);
        Self {
            meta,
            standard,
            folded,
        }
    }
}

#[serde_as]
#[derive(Deserialize, Serialize, Debug)]
pub struct StatsVec {
    #[serde_as(as = "TimestampSeconds<i64>")]
    pub updated_at: DateTime<Utc>,
    pub stats: Vec<Stats>,
}

impl From<Vec<TopTrackVec>> for StatsVec {
    fn from(top_track_vecs: Vec<TopTrackVec>) -> Self {
        Self {
            updated_at: top_track_vecs
                .iter()
                .map(|s| s.meta.updated_at)
                .max()
                .unwrap_or_default(),
            stats: top_track_vecs
                .into_iter()
                .filter(|ttv| !ttv.tracks.is_empty())
                .map(Stats::from)
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Standard;
    use crate::key::{Key, RootNote, Scale};
    use crate::track::Track;
    use chrono::TimeDelta;

    fn get_track(release_id: u64, release_track_count: Option<usize>) -> Track {
        Track {
            bpm: 128,
            key: Key {
                root_note: RootNote::A,
                scale: Scale::Minor,
            },
            label: "Label".to_string(),
            duration: TimeDelta::zero(),
            specific_genre: None,
            sub_genre: None,
            release_id,
            release_track_count,
        }
    }

    #[test]
    fn test_release_size() {
        let standard = Standard::from(vec![
            get_track(1, Some(1)),
            get_track(2, Some(1)),
            get_track(3, Some(14)),
            get_track(3, Some(14)),
            get_track(4, None),
        ]);
        let sizes: Vec<_> = standard
            .release_size
            .unwrap()
            .iter()
            .map(|item| (item.value, item.weighted_count.count))
            .collect();

        assert_eq!(sizes, [(1, 2), (14, 1)]);
    }

    #[test]
    fn test_release_size_hidden() {
        let standard = Standard::from(vec![get_track(1, None)]);

        assert!(standard.release_size.is_none());
    }
}
