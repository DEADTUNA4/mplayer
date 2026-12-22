use reqwest::blocking::Client;
use serde::Deserialize;

const API_BASE: &str = "https://api.deezer.com";

#[derive(Debug, Clone, Deserialize)]
pub struct Track {
    pub id: u64,
    pub title: String,
    pub link: String,
    pub duration: u32,
    pub preview: Option<String>,
    pub artist: Artist,
    pub album: Album,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Artist {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Album {
    pub title: String,
    pub cover_medium: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    data: Vec<Track>,
}

pub fn search_tracks(query: &str) -> Result<Vec<Track>, String> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }

    let client = Client::builder()
        .user_agent(concat!("MPlayer/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("Could not create network client: {e}"))?;

    let response = client
        .get(format!("{API_BASE}/search/track"))
        .query(&[("q", query), ("limit", "30")])
        .send()
        .map_err(|e| format!("Deezer request failed: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Deezer returned an error: {e}"))?;

    let body: SearchResponse = response
        .json()
        .map_err(|e| format!("Could not read Deezer response: {e}"))?;

    Ok(body.data)
}
