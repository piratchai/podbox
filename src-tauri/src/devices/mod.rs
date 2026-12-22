// PodBox — Device Management Module
// Handles discovery, enumeration and basic operations for connected iPod devices

pub mod discovery;
pub mod rockwheel;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Represents a single connected iPod device
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpodDevice {
    /// Unique identifier for this device instance
    pub id: String,
    /// Serial number (e.g., F24L10KJH8P2)
    pub serial_number: String,
    /// Device model name (e.g., "iPod touch 5G", "iPod classic")
    pub model: String,
    /// Model suffix extracted from hardware ID
    pub model_suffix: String,
    /// Total storage capacity in bytes
    pub capacity: u64,
    /// Remaining free space in bytes
    pub remain_capacity: u64,
    /// Windows drive letter (e.g., "I:")
    pub disk_letter: String,
    /// Physical device path
    pub disk_physical: String,
    /// Manufacturer info
    pub manufacture: String,
    /// Device color/icon indicator
    pub color: String,
    /// Icon asset path
    pub icon_path: String,
    /// Whether Thai language support is available on this device
    pub support_thai_lang: bool,
    /// Whether TTS (text-to-speech) is supported
    pub support_tts: bool,
    /// Year of device model release
    pub year: u16,
    /// Week of manufacturing
    pub week: u16,
    /// Access token for shop/CDN features
    pub access_token: String,
    /// Secret token for authentication
    pub secret_token: String,
    /// CDN endpoint URL
    pub cdn_endpoint: String,
    /// Updater family ID
    pub updater_family_id: String,
    /// Whether software was installed before
    pub is_install_before: bool,
    /// Whether this is a Mac-only compatible device
    pub is_mac: bool,
    /// Free install remainder space
    pub free_install_remain: u64,
    /// Audio input type (headphones/speaker)
    pub headphones: bool,
}

/// List of all connected iPod devices
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceList {
    pub devices: Vec<IpodDevice>,
    pub count: usize,
    pub last_scanned: String,
}

impl IpodDevice {
    /// Calculate formatted capacity string (e.g., "32 GB")
    pub fn format_capacity(&self) -> String {
        size_suffix(self.capacity)
    }

    /// Calculate formatted free space string
    pub fn format_free_space(&self) -> String {
        size_suffix(self.remain_capacity)
    }

    /// Get total used space
    pub fn used_space(&self) -> u64 {
        self.capacity.saturating_sub(self.remain_capacity)
    }

    /// Calculate usage percentage
    pub fn usage_percent(&self) -> f64 {
        if self.capacity == 0 { return 0.0; }
        let used = self.used_space();
        (used as f64 / self.capacity as f64) * 100.0
    }
}

/// Human-readable size suffix (bytes → KB/MB/GB/TB)
pub fn size_suffix(mut bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if bytes == 0 { return "0 B".to_string(); }
    let mut idx = 0;
    while bytes >= 1024 && idx < UNITS.len() - 1 {
        bytes /= 1024;
        idx += 1;
    }
    format!("{} {}", bytes, UNITS[idx])
}

/// Check if a file extension is supported for syncing
///
/// Accepts an extension with or without its leading dot (`"mp3"`, `".mp3"`) or
/// a whole path (`"/iPod_Control/Music/F00/song.MP3"`), which is how the
/// callers in `media::tags` pass it. Matching is case-insensitive.
pub fn is_support_extension(ext: &str) -> bool {
    let lower = ext.to_lowercase();
    let name = lower.rsplit(['/', '\\']).next().unwrap_or("");
    let ext = match name.rsplit_once('.') {
        Some((_, suffix)) => suffix,
        None => name,
    };

    SUPPORTED_EXTENSIONS
        .iter()
        .any(|supported| supported.trim_start_matches('.') == ext)
}

/// Get list of all supported file extensions
pub fn get_all_support_extensions() -> &'static [&'static str] {
    &SUPPORTED_EXTENSIONS
}

/// Supported music/audio formats for iPod sync
const SUPPORTED_EXTENSIONS: &[&str] = &[
    ".mp3", ".m4a", ".wav", ".flac", ".ogg", ".aac", ".alac",
];
