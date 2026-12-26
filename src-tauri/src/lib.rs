use chrono::Utc;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

const TMDB_BASE_URL: &str = "https://api.tmdb.org/3/";
const SUPABASE_STORAGE_LIMIT_BYTES: u64 = 500 * 1024 * 1024; // 500 MB

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AndroidWatchlistItem {
    pub id: i64,
    pub media_type: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poster_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backdrop_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genre_ids: Option<Vec<i32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_date: Option<String>,
    pub status: String,
    pub added_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interrupted_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_rating: Option<f64>,
    pub is_pinned: bool,
    pub is_favorite: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_rating: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AndroidSeasonEntity {
    pub season_id: i64,
    pub show_id: i64,
    pub season_number: i32,
    pub name: String,
    pub episode_count: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub air_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poster_path: Option<String>,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season_started_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season_finished_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season_interrupted_at: Option<String>,
    pub season_added_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season_user_rating: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season_avg_rating: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub season_notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_ep_watched: Option<i32>,
    pub cached_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AndroidCustomList {
    pub id: i64,
    pub name: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub ids: Vec<i64>,
    pub is_pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDataV4 {
    pub version: i32,
    pub watchlist: Vec<AndroidWatchlistItem>,
    pub tv_seasons: Vec<AndroidSeasonEntity>,
    pub movie_lists: Vec<AndroidCustomList>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageStats {
    pub used_bytes: u64,
    pub limit_bytes: u64,
    pub used_percent: f64,
    pub row_count: usize,
}

fn app_data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data dir: {}", e))?;
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create app data dir: {}", e))?;
    Ok(dir)
}

fn cache_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app_data_dir(app)?.join("cache");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create cache dir: {}", e))?;
    Ok(dir)
}

fn sanitize_key(key: &str) -> String {
    key.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn map_web_status_to_android(status: &str) -> String {
    match status.to_lowercase().as_str() {
        "watching" | "in_progress" => "WATCHING".to_string(),
        "completed" | "watched" | "finished" => "FINISHED".to_string(),
        "dropped" | "interrupted" | "paused" | "on_hold" => "INTERRUPTED".to_string(),
        "WANT_TO_WATCH" | "WATCHING" | "FINISHED" | "INTERRUPTED" => status.to_uppercase(),
        _ => "WANT_TO_WATCH".to_string(),
    }
}

fn map_android_status_to_web(status: &str) -> String {
    match status.to_uppercase().as_str() {
        "WATCHING" => "watching".to_string(),
        "FINISHED" | "COMPLETED" => "completed".to_string(),
        "INTERRUPTED" => "dropped".to_string(),
        _ => "plan_to_watch".to_string(),
    }
}

fn strip_tmdb_image_base(url: Option<&str>) -> Option<String> {
    let u = url?;
    if u.is_empty() {
        return None;
    }
    if let Some(idx) = u.find("/t/p/") {
        let rest = &u[idx + 5..];
        if let Some(slash) = rest.find('/') {
            return Some(rest[slash..].to_string());
        }
    }
    Some(u.to_string())
}

/// Converts a web backup payload (`states` / `mediaCache` / `customLists`) into Android ExportData v4.
/// If the input is already in Android ExportData v4 format (`version: 4`, `watchlist`), it is normalized and returned.
fn web_to_android_v4(raw: &Value) -> Result<ExportDataV4, String> {
    if raw.get("version").and_then(|v| v.as_i64()) == Some(4) && raw.get("watchlist").is_some() {
        let parsed: ExportDataV4 = serde_json::from_value(raw.clone())
            .map_err(|e| format!("Invalid ExportData v4 payload: {}", e))?;
        return Ok(parsed);
    }

    let now_iso = Utc::now().to_rfc3339();
    let now_ms = Utc::now().timestamp_millis();

    let mut watchlist = Vec::new();
    let mut tv_seasons = Vec::new();
    let mut movie_lists = Vec::new();

    let media_map: HashMap<String, &Value> = raw
        .get("mediaCache")
        .and_then(|v| v.as_object())
        .map(|obj| obj.iter().map(|(k, v)| (k.clone(), v)).collect())
        .unwrap_or_default();

    if let Some(states) = raw.get("states").and_then(|v| v.as_object()) {
        for (key, state) in states {
            let media = media_map.get(key).copied();
            let numeric_id = media
                .and_then(|m| m.get("tmdbId").and_then(|v| v.as_i64()))
                .or_else(|| key.parse::<i64>().ok())
                .unwrap_or_else(|| {
                    let mut hash: i64 = 0;
                    for b in key.bytes() {
                        hash = hash.wrapping_mul(31).wrapping_add(b as i64);
                    }
                    hash.abs()
                });

            let media_type = media
                .and_then(|m| m.get("type").and_then(|v| v.as_str()))
                .unwrap_or("movie")
                .to_string();

            let title = media
                .and_then(|m| m.get("title").and_then(|v| v.as_str()))
                .unwrap_or(key)
                .to_string();

            let status_raw = state
                .get("status")
                .and_then(|v| v.as_str())
                .unwrap_or("plan_to_watch");

            let item = AndroidWatchlistItem {
                id: numeric_id,
                media_type: media_type.clone(),
                title,
                overview: media
                    .and_then(|m| m.get("overview").and_then(|v| v.as_str()))
                    .map(|s| s.to_string()),
                poster_path: strip_tmdb_image_base(
                    media.and_then(|m| m.get("posterUrl").and_then(|v| v.as_str())),
                ),
                backdrop_path: strip_tmdb_image_base(
                    media.and_then(|m| m.get("backdropUrl").and_then(|v| v.as_str())),
                ),
                genre_ids: None,
                release_date: media
                    .and_then(|m| m.get("releaseDate").and_then(|v| v.as_str()))
                    .map(|s| s.to_string()),
                status: map_web_status_to_android(status_raw),
                added_date: state
                    .get("addedAt")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&now_iso)
                    .to_string(),
                started_date: state
                    .get("startedAt")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                finished_date: state
                    .get("completedAt")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                interrupted_at: None,
                avg_rating: media.and_then(|m| m.get("tmdbRating").and_then(|v| v.as_f64())),
                is_pinned: state
                    .get("isPinned")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                is_favorite: state
                    .get("isFavorite")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                user_rating: state.get("rating").and_then(|v| v.as_f64()),
                notes: state
                    .get("notes")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                folder: None,
            };
            watchlist.push(item);

            if media_type == "tv" {
                if let Some(progress) = state.get("tvProgress") {
                    let current_season = progress
                        .get("currentSeason")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(1) as i32;
                    let current_ep = progress
                        .get("currentEpisode")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0) as i32;
                    tv_seasons.push(AndroidSeasonEntity {
                        season_id: 0,
                        show_id: numeric_id,
                        season_number: current_season,
                        name: format!("Season {}", current_season),
                        episode_count: current_ep,
                        air_date: None,
                        poster_path: None,
                        status: map_web_status_to_android(status_raw),
                        season_started_date: None,
                        season_finished_date: None,
                        season_interrupted_at: None,
                        season_added_date: now_iso.clone(),
                        season_user_rating: None,
                        season_avg_rating: None,
                        season_notes: None,
                        last_ep_watched: Some(current_ep),
                        cached_at: now_ms,
                    });
                }
            }
        }
    }

    if let Some(lists) = raw.get("customLists").and_then(|v| v.as_array()) {
        for (idx, list) in lists.iter().enumerate() {
            let ids = list
                .get("itemIds")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_i64().or_else(|| x.as_str()?.parse::<i64>().ok()))
                        .collect()
                })
                .unwrap_or_default();
            movie_lists.push(AndroidCustomList {
                id: list
                    .get("id")
                    .and_then(|v| v.as_i64())
                    .unwrap_or((idx + 1) as i64),
                name: list
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Untitled List")
                    .to_string(),
                description: list
                    .get("description")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                icon: None,
                ids,
                is_pinned: list
                    .get("isPinned")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
            });
        }
    }

    Ok(ExportDataV4 {
        version: 4,
        watchlist,
        tv_seasons,
        movie_lists,
    })
}

/// Converts Android ExportData v4 into a web-friendly object while preserving the original v4 payload.
fn android_v4_to_web(data: &ExportDataV4) -> Value {
    let mut states = serde_json::Map::new();
    let mut media_cache = serde_json::Map::new();

    for item in &data.watchlist {
        let key = item.id.to_string();
        let poster_url = item
            .poster_path
            .as_deref()
            .map(|p| {
                if p.starts_with("http") {
                    p.to_string()
                } else {
                    format!("https://image.tmdb.org/t/p/w500{}", p)
                }
            })
            .unwrap_or_default();
        let backdrop_url = item
            .backdrop_path
            .as_deref()
            .map(|p| {
                if p.starts_with("http") {
                    p.to_string()
                } else {
                    format!("https://image.tmdb.org/t/p/w1280{}", p)
                }
            })
            .unwrap_or_default();

        let year = item
            .release_date
            .as_deref()
            .and_then(|d| d.get(0..4))
            .and_then(|y| y.parse::<i32>().ok())
            .unwrap_or(0);

        media_cache.insert(
            key.clone(),
            json!({
                "id": key,
                "tmdbId": item.id,
                "type": item.media_type,
                "title": item.title,
                "originalTitle": item.title,
                "releaseDate": item.release_date.clone().unwrap_or_default(),
                "year": year,
                "overview": item.overview.clone().unwrap_or_default(),
                "posterUrl": poster_url,
                "backdropUrl": backdrop_url,
                "tmdbRating": item.avg_rating,
                "voteCount": 0,
                "genres": [],
                "cast": [],
                "crew": [],
                "metadataSource": "cache"
            }),
        );

        let matching_season = data.tv_seasons.iter().find(|s| s.show_id == item.id);
        let tv_progress = matching_season.map(|s| {
            json!({
                "currentSeason": s.season_number,
                "currentEpisode": s.last_ep_watched.unwrap_or(0),
                "completedEpisodes": {}
            })
        });

        states.insert(
            key.clone(),
            json!({
                "mediaId": key,
                "status": map_android_status_to_web(&item.status),
                "isFavorite": item.is_favorite,
                "isPinned": item.is_pinned,
                "rating": item.user_rating,
                "notes": item.notes,
                "addedAt": item.added_date,
                "startedAt": item.started_date,
                "completedAt": item.finished_date,
                "tvProgress": tv_progress
            }),
        );
    }

    let custom_lists: Vec<Value> = data
        .movie_lists
        .iter()
        .map(|l| {
            json!({
                "id": l.id.to_string(),
                "name": l.name,
                "description": l.description,
                "isPinned": l.is_pinned,
                "itemIds": l.ids.iter().map(|id| id.to_string()).collect::<Vec<String>>()
            })
        })
        .collect();

    json!({
        "androidV4": data,
        "states": states,
        "mediaCache": media_cache,
        "customLists": custom_lists
    })
}

fn supabase_headers(anon_key: &str) -> Result<HeaderMap, String> {
    let mut headers = HeaderMap::new();
    let apikey = HeaderValue::from_str(anon_key).map_err(|e| format!("Invalid anon key: {}", e))?;
    let auth = HeaderValue::from_str(&format!("Bearer {}", anon_key))
        .map_err(|e| format!("Invalid auth header: {}", e))?;
    headers.insert("apikey", apikey);
    headers.insert(AUTHORIZATION, auth);
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    Ok(headers)
}

#[tauri::command]
fn export_ehp_file(path: String, payload: Value) -> Result<String, String> {
    let v4 = web_to_android_v4(&payload)?;
    let json_text = serde_json::to_string_pretty(&v4)
        .map_err(|e| format!("Failed to serialize backup: {}", e))?;
    fs::write(&path, json_text).map_err(|e| format!("Failed to write .ehp file: {}", e))?;
    Ok(path)
}

#[tauri::command]
fn import_ehp_file(path: String) -> Result<Value, String> {
    let content =
        fs::read_to_string(&path).map_err(|e| format!("Failed to read .ehp file: {}", e))?;
    let v4: ExportDataV4 =
        serde_json::from_str(&content).map_err(|e| format!("Invalid .ehp v4 JSON: {}", e))?;
    if v4.version != 4 {
        return Err(format!("Unsupported backup version: {}", v4.version));
    }
    Ok(android_v4_to_web(&v4))
}

#[tauri::command]
fn set_linked_ehp_path(app: AppHandle, path: String) -> Result<(), String> {
    let cfg = app_data_dir(&app)?.join("linked_ehp_path.txt");
    fs::write(cfg, path).map_err(|e| format!("Failed to save linked path: {}", e))
}

#[tauri::command]
fn get_linked_ehp_path(app: AppHandle) -> Result<Option<String>, String> {
    let cfg = app_data_dir(&app)?.join("linked_ehp_path.txt");
    if !cfg.exists() {
        return Ok(None);
    }
    let path = fs::read_to_string(cfg).map_err(|e| format!("Failed to read linked path: {}", e))?;
    let trimmed = path.trim().to_string();
    if trimmed.is_empty() {
        Ok(None)
    } else {
        Ok(Some(trimmed))
    }
}

#[tauri::command]
fn save_linked_ehp(app: AppHandle, payload: Value) -> Result<String, String> {
    let path = get_linked_ehp_path(app)?
        .ok_or_else(|| "No persistent .ehp file is currently linked".to_string())?;
    export_ehp_file(path, payload)
}

#[tauri::command]
fn load_linked_ehp(app: AppHandle) -> Result<Value, String> {
    let path = get_linked_ehp_path(app)?
        .ok_or_else(|| "No persistent .ehp file is currently linked".to_string())?;
    import_ehp_file(path)
}

#[tauri::command]
async fn supabase_test_connection(project_url: String, anon_key: String) -> Result<String, String> {
    let base = project_url.trim_end_matches('/');
    let url = format!("{}/rest/v1/ehsaanplay_backups?select=id&limit=1", base);
    let client = reqwest::Client::new();
    let resp = client
        .get(&url)
        .headers(supabase_headers(&anon_key)?)
        .send()
        .await
        .map_err(|e| format!("Connection error: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Supabase error ({}): {}", status, body));
    }
    Ok("Connected to public.ehsaanplay_backups successfully".to_string())
}

#[tauri::command]
async fn supabase_push_backup(
    project_url: String,
    anon_key: String,
    sync_id: String,
    payload: Value,
) -> Result<String, String> {
    let v4 = web_to_android_v4(&payload)?;
    let base = project_url.trim_end_matches('/');
    let url = format!("{}/rest/v1/ehsaanplay_backups", base);
    let mut headers = supabase_headers(&anon_key)?;
    headers.insert(
        "Prefer",
        HeaderValue::from_static("resolution=merge-duplicates,return=minimal"),
    );

    let body = json!({
        "id": sync_id,
        "payload": v4,
        "updated_at": Utc::now().to_rfc3339()
    });

    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .headers(headers)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Push failed: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("Push error ({}): {}", status, text));
    }
    Ok("Backup pushed successfully".to_string())
}

#[tauri::command]
async fn supabase_pull_restore(
    project_url: String,
    anon_key: String,
    sync_id: String,
) -> Result<Value, String> {
    let base = project_url.trim_end_matches('/');
    let url = format!(
        "{}/rest/v1/ehsaanplay_backups?id=eq.{}&select=id,payload,updated_at",
        base, sync_id
    );
    let client = reqwest::Client::new();
    let resp = client
        .get(&url)
        .headers(supabase_headers(&anon_key)?)
        .send()
        .await
        .map_err(|e| format!("Pull failed: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("Pull error ({}): {}", status, text));
    }

    let rows: Vec<Value> = resp
        .json()
        .await
        .map_err(|e| format!("Invalid Supabase response: {}", e))?;

    let row = rows
        .first()
        .ok_or_else(|| format!("No backup found for Sync ID '{}'", sync_id))?;

    let payload_val = row
        .get("payload")
        .ok_or_else(|| "Backup row is missing payload column".to_string())?;

    let v4: ExportDataV4 = serde_json::from_value(payload_val.clone())
        .map_err(|e| format!("Invalid ExportData v4 in Supabase payload: {}", e))?;

    Ok(android_v4_to_web(&v4))
}

#[tauri::command]
async fn supabase_get_storage_stats(
    project_url: String,
    anon_key: String,
) -> Result<StorageStats, String> {
    let base = project_url.trim_end_matches('/');
    let url = format!("{}/rest/v1/ehsaanplay_backups?select=payload", base);
    let client = reqwest::Client::new();
    let resp = client
        .get(&url)
        .headers(supabase_headers(&anon_key)?)
        .send()
        .await
        .map_err(|e| format!("Storage stats request failed: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("Stats error ({}): {}", status, text));
    }

    let rows: Vec<Value> = resp
        .json()
        .await
        .map_err(|e| format!("Invalid stats response: {}", e))?;

    let used_bytes: u64 = rows
        .iter()
        .map(|r| serde_json::to_vec(r).map(|b| b.len() as u64).unwrap_or(0))
        .sum();
    let used_percent = (used_bytes as f64 / SUPABASE_STORAGE_LIMIT_BYTES as f64) * 100.0;

    Ok(StorageStats {
        used_bytes,
        limit_bytes: SUPABASE_STORAGE_LIMIT_BYTES,
        used_percent,
        row_count: rows.len(),
    })
}

#[tauri::command]
async fn tmdb_fetch(
    app: AppHandle,
    endpoint: String,
    api_key: String,
) -> Result<Value, String> {
    let clean_ep = endpoint.trim_start_matches('/');
    let sep = if clean_ep.contains('?') { '&' } else { '?' };
    let url = format!("{}{}{}api_key={}", TMDB_BASE_URL, clean_ep, sep, api_key);

    let cache_file = cache_dir(&app)?.join(format!("tmdb_{}.json", sanitize_key(clean_ep)));
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;

    match client.get(&url).send().await {
        Ok(resp) if resp.status().is_success() => {
            let val: Value = resp
                .json()
                .await
                .map_err(|e| format!("TMDB JSON error: {}", e))?;
            if let Ok(serialized) = serde_json::to_string(&val) {
                let _ = fs::write(&cache_file, serialized);
            }
            Ok(val)
        }
        _ => {
            if cache_file.exists() {
                let cached = fs::read_to_string(&cache_file)
                    .map_err(|e| format!("Cache read error: {}", e))?;
                serde_json::from_str(&cached).map_err(|e| format!("Cache parse error: {}", e))
            } else {
                Err("TMDB request failed and no cached response is available".to_string())
            }
        }
    }
}

#[tauri::command]
fn cache_set(app: AppHandle, key: String, value: Value) -> Result<(), String> {
    let file = cache_dir(&app)?.join(format!("{}.json", sanitize_key(&key)));
    let text = serde_json::to_string(&value).map_err(|e| format!("Serialize error: {}", e))?;
    fs::write(file, text).map_err(|e| format!("Cache write error: {}", e))
}

#[tauri::command]
fn cache_get(app: AppHandle, key: String) -> Result<Option<Value>, String> {
    let file = cache_dir(&app)?.join(format!("{}.json", sanitize_key(&key)));
    if !file.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(file).map_err(|e| format!("Cache read error: {}", e))?;
    let val = serde_json::from_str(&text).map_err(|e| format!("Cache parse error: {}", e))?;
    Ok(Some(val))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            export_ehp_file,
            import_ehp_file,
            set_linked_ehp_path,
            get_linked_ehp_path,
            save_linked_ehp,
            load_linked_ehp,
            supabase_test_connection,
            supabase_push_backup,
            supabase_pull_restore,
            supabase_get_storage_stats,
            tmdb_fetch,
            cache_set,
            cache_get
        ])
        .run(tauri::generate_context!())
        .expect("error while running Ehsaanplay desktop");
}
