// PodBox — Shop / API Module  
// Handles communication with music shop backend for purchasing and syncing tracks
// Previously connected to ipod.zugetor.com — now uses a generic shop API

use serde::{Deserialize, Serialize};

/// A single track available in the shop catalog
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopTrack {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub duration_seconds: u32,
    pub price_cents: u32,
    pub currency: String,
    pub cover_url: String,
    pub download_url: String,
    pub is_available: bool,
}

/// Purchase response from the shop
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseResponse {
    pub success: bool,
    pub download_url: Option<String>,
    pub error: Option<String>,
    pub transaction_id: String,
}

/// Fetch the current shop catalog (music available for purchase)
#[tauri::command]
pub async fn get_shop_catalog(_token: &str) -> Result<Vec<ShopTrack>, String> {
    // In production, call the shop API endpoint
    // GET https://api.podbox.app/v1/catalog?token=<auth_token>
    
    // For demo purposes, return sample data
    Ok(vec![
        ShopTrack {
            id: "track_001".to_string(),
            title: "Sample Track 1".to_string(),
            artist: "Demo Artist".to_string(),
            album: "Demo Album".to_string(),
            genre: "Electronic".to_string(),
            duration_seconds: 245,
            price_cents: 99,
            currency: "USD".to_string(),
            cover_url: "/catalog/cover_001.jpg".to_string(),
            download_url: "/download/track_001.m4a".to_string(),
            is_available: true,
        },
        ShopTrack {
            id: "track_002".to_string(),
            title: "Sample Track 2".to_string(),
            artist: "Demo Artist 2".to_string(),
            album: "Demo Album 2".to_string(),
            genre: "Rock".to_string(),
            duration_seconds: 198,
            price_cents: 79,
            currency: "USD".to_string(),
            cover_url: "/catalog/cover_002.jpg".to_string(),
            download_url: "/download/track_002.m4a".to_string(),
            is_available: true,
        },
    ])
}

/// Purchase a specific track
#[tauri::command]
pub async fn purchase_track(
    _token: &str,
    track_id: &str,
) -> Result<PurchaseResponse, String> {
    // In production, POST to the shop API
    // POST https://api.podbox.app/v1/purchase
    // Body: { track_id, token }
    
    let _ = (_token, track_id);
    
    Err("Shop integration requires API endpoint configuration".to_string())
}
