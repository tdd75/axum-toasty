use std::{collections::HashSet, io::Cursor, sync::Arc, time::Duration};

use eyre::Result;
use lofty::{
    file::TaggedFileExt,
    picture::PictureType,
    probe::Probe,
    tag::{Accessor, Tag},
};
use reqwest::Client;
use serde::Deserialize;
use tokio::{sync::Mutex, time::Instant};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// What a track is, read from its tags or, failing that, its file name.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TrackInfo {
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    /// Artwork embedded in the file itself.
    pub picture: Option<Vec<u8>>,
}

/// Reads a track's tags, falling back to an `Artist - Title` file name.
pub fn track_info(bytes: Option<&[u8]>, file_name: &str) -> TrackInfo {
    let mut info = from_file_name(file_name);
    let Some(tagged) = bytes.and_then(|bytes| {
        Probe::new(Cursor::new(bytes))
            .guess_file_type()
            .ok()?
            .read()
            .ok()
    }) else {
        return info;
    };
    let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) else {
        return info;
    };
    if let Some(title) = non_empty(tag.title().as_deref()) {
        info.title = title;
        info.artist = non_empty(tag.artist().as_deref()).or(info.artist);
    } else if let Some(artist) = non_empty(tag.artist().as_deref()) {
        info.artist = Some(artist);
    }
    info.album = non_empty(tag.album().as_deref());
    info.picture = picture(tag);
    info
}

/// Download sites name files like `Title_Artist_-1234567` or `Title - Artist _ Site tag`,
/// so both separators split fields, and long ids and site tags are dropped.
fn from_file_name(file_name: &str) -> TrackInfo {
    let stem = file_name
        .rsplit_once('.')
        .map_or(file_name, |(stem, _)| stem);
    // Chinese songs often carry a Vietnamese transliteration next to the original title and
    // artist, which only the original finds.
    let originals = cjk_runs(stem);
    if let Some(title) = originals.first() {
        return TrackInfo {
            title: title.clone(),
            artist: originals.get(1).cloned(),
            ..Default::default()
        };
    }
    let mut parts = stem
        .split(" - ")
        .flat_map(|part| part.split('_'))
        .map(|part| without_site_tag(part.trim().trim_start_matches('-')))
        .filter(|part| !part.is_empty() && !is_id(part));
    let first = parts.next().unwrap_or_else(|| stem.trim().to_string());
    match parts.next() {
        Some(second) => TrackInfo {
            title: second,
            artist: Some(first),
            ..Default::default()
        },
        None => TrackInfo {
            title: first,
            ..Default::default()
        },
    }
}

fn cjk_runs(text: &str) -> Vec<String> {
    text.split(|c: char| !is_cjk(c))
        .filter(|run| !run.is_empty())
        .map(str::to_string)
        .collect()
}

fn is_cjk(c: char) -> bool {
    matches!(c,
        '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{ac00}'..='\u{d7af}')
}

fn is_id(part: &str) -> bool {
    part.len() >= 6 && part.chars().all(|c| c.is_ascii_digit())
}

/// Cuts off blurbs such as "Bài Hát Được Yêu Thích Trên TikTok", "Nhạc Tik tok" or "Lyric Video".
fn without_site_tag(part: &str) -> String {
    let words: Vec<&str> = part.split_whitespace().collect();
    let lower: Vec<String> = words.iter().map(|word| word.to_lowercase()).collect();
    let next = |index: usize| lower.get(index + 1).map_or("", String::as_str);
    let end = (0..words.len())
        .find(|&index| {
            let word = lower[index].trim_start_matches(['(', '[']);
            matches!(word, "tiktok" | "lyric" | "lyrics" | "official" | "mv")
                || word.contains("kbps")
                || (word == "tik" && next(index) == "tok")
                || (word == "nhạc" && next(index).starts_with("tik"))
                || (word == "bài" && next(index) == "hát")
        })
        .unwrap_or(words.len());
    words[..end].join(" ")
}

fn picture(tag: &Tag) -> Option<Vec<u8>> {
    let pictures = tag.pictures();
    pictures
        .iter()
        .find(|picture| picture.pic_type() == PictureType::CoverFront)
        .or_else(|| pictures.first())
        .map(|picture| picture.data().to_vec())
}

fn non_empty(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// Spaces out calls to one API so concurrent searches stay under its rate limit.
#[derive(Debug)]
struct Pace {
    gap: Duration,
    next: Mutex<Instant>,
}

impl Pace {
    fn new(gap: Duration) -> Arc<Self> {
        Arc::new(Self {
            gap,
            next: Mutex::new(Instant::now()),
        })
    }

    async fn wait(&self) {
        let mut next = self.next.lock().await;
        tokio::time::sleep_until(*next).await;
        *next = Instant::now() + self.gap;
    }
}

/// Looks up album artwork by title and artist: on Deezer first, whose rate limit is generous,
/// then on the iTunes Search API, which allows only about 20 searches a minute. Neither needs a key.
#[derive(Debug, Clone)]
pub struct CoverSearch {
    itunes: String,
    deezer: Option<String>,
    itunes_pace: Arc<Pace>,
    deezer_pace: Arc<Pace>,
    http: Client,
}

impl Default for CoverSearch {
    fn default() -> Self {
        Self::new("https://itunes.apple.com/search", Duration::from_secs(3))
            .with_deezer("https://api.deezer.com/search", Duration::from_millis(150))
    }
}

/// A song found online, whichever API it came from.
struct Candidate {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    artwork: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ItunesResult {
    track_name: Option<String>,
    artist_name: Option<String>,
    collection_name: Option<String>,
    artwork_url100: Option<String>,
}

#[derive(Deserialize)]
struct ItunesResponse {
    results: Vec<ItunesResult>,
}

#[derive(Deserialize)]
struct DeezerName {
    name: Option<String>,
}

#[derive(Deserialize)]
struct DeezerAlbum {
    title: Option<String>,
    cover_xl: Option<String>,
}

#[derive(Deserialize)]
struct DeezerResult {
    title: Option<String>,
    artist: Option<DeezerName>,
    album: Option<DeezerAlbum>,
}

#[derive(Deserialize)]
struct DeezerResponse {
    #[serde(default)]
    data: Vec<DeezerResult>,
}

impl CoverSearch {
    /// Searches iTunes only, `interval` apart.
    pub fn new(itunes: &str, interval: Duration) -> Self {
        Self {
            itunes: itunes.to_string(),
            deezer: None,
            itunes_pace: Pace::new(interval),
            deezer_pace: Pace::new(Duration::ZERO),
            http: Client::new(),
        }
    }

    /// Tries Deezer first, `interval` apart.
    pub fn with_deezer(mut self, deezer: &str, interval: Duration) -> Self {
        self.deezer = Some(deezer.to_string());
        self.deezer_pace = Pace::new(interval);
        self
    }

    /// The artwork URL of the best matching song, or `None` when nothing is close enough.
    pub async fn find(&self, track: &TrackInfo) -> Result<Option<String>> {
        let term = match &track.artist {
            Some(artist) => format!("{} {}", clean(artist), clean(&track.title)),
            None => clean(&track.title),
        };
        if term.trim().is_empty() {
            return Ok(None);
        }
        if let Some(deezer) = &self.deezer {
            match self.deezer(deezer, &term).await {
                Ok(candidates) => {
                    if let Some(url) = best(track, candidates) {
                        return Ok(Some(url));
                    }
                }
                Err(error) => tracing::warn!("Deezer cover search failed: {error}"),
            }
        }
        let candidates = self.itunes(&term).await?;
        Ok(best(track, candidates).map(|url| url.replace("100x100bb", "600x600bb")))
    }

    async fn deezer(&self, endpoint: &str, term: &str) -> Result<Vec<Candidate>> {
        self.deezer_pace.wait().await;
        let response: DeezerResponse = self
            .http
            .get(endpoint)
            .query(&[("q", term), ("limit", "10")])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok(response
            .data
            .into_iter()
            .map(|result| Candidate {
                title: result.title,
                artist: result.artist.and_then(|artist| artist.name),
                album: result.album.as_ref().and_then(|album| album.title.clone()),
                artwork: result.album.and_then(|album| album.cover_xl),
            })
            .collect())
    }

    async fn itunes(&self, term: &str) -> Result<Vec<Candidate>> {
        self.itunes_pace.wait().await;
        let response: ItunesResponse = self
            .http
            .get(&self.itunes)
            .query(&[
                ("term", term),
                ("media", "music"),
                ("entity", "song"),
                ("limit", "10"),
            ])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok(response
            .results
            .into_iter()
            .map(|result| Candidate {
                title: result.track_name,
                artist: result.artist_name,
                album: result.collection_name,
                artwork: result.artwork_url100,
            })
            .collect())
    }

    pub async fn download(&self, url: &str) -> Result<Vec<u8>> {
        Ok(self
            .http
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?
            .to_vec())
    }
}

fn best(track: &TrackInfo, candidates: Vec<Candidate>) -> Option<String> {
    candidates
        .into_iter()
        .filter_map(|candidate| {
            // Names are written `Artist - Title` as often as `Title - Artist`.
            let score = match score(track, &candidate) {
                Some(score) => Some(score),
                None => score(&swapped(track)?, &candidate),
            }?;
            Some((score, candidate.artwork?))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, url)| url)
}

fn swapped(track: &TrackInfo) -> Option<TrackInfo> {
    Some(TrackInfo {
        title: track.artist.clone()?,
        artist: Some(track.title.clone()),
        ..track.clone()
    })
}

/// How well a result matches, or `None` when the title or artist is too far off.
fn score(track: &TrackInfo, result: &Candidate) -> Option<f64> {
    let title = similarity(&track.title, result.title.as_deref()?);
    if title < 0.6 {
        return None;
    }
    let artist = match &track.artist {
        Some(artist) => {
            let artist = coverage(artist, result.artist.as_deref().unwrap_or_default());
            if artist < 0.5 {
                return None;
            }
            artist
        }
        None => 0.0,
    };
    let album = match (&track.album, result.album.as_deref()) {
        (Some(album), Some(name)) => similarity(album, name),
        _ => 0.0,
    };
    Some(title * 2.0 + artist + album * 0.5)
}

/// Shared words over the larger word count, so extra words on either side lower it.
fn similarity(a: &str, b: &str) -> f64 {
    let (a, b) = (words(a), words(b));
    let larger = a.len().max(b.len());
    if larger == 0 {
        return 0.0;
    }
    a.intersection(&b).count() as f64 / larger as f64
}

/// Share of `wanted`'s words found in `found`, so featured artists don't count against it.
fn coverage(wanted: &str, found: &str) -> f64 {
    let (wanted, found) = (words(wanted), words(found));
    if wanted.is_empty() {
        return 0.0;
    }
    wanted.intersection(&found).count() as f64 / wanted.len() as f64
}

/// Lowercased words with accents dropped, since sites spell "Trương" as "Truong" too.
fn words(text: &str) -> HashSet<String> {
    clean(text)
        .to_lowercase()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .map(|c| if c == 'đ' { 'd' } else { c })
        .collect::<String>()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// Drops bracketed extras such as "(Official Video)" or "[Lyrics]".
fn clean(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
