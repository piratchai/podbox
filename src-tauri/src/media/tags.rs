// PodBox — Music & Media Tag Management Module
// Reads and writes ID3 tags using the `id3` crate for MP3/M4A support
// Also handles music library enumeration on connected iPod devices

use id3::TagLike;
use serde::{Deserialize, Serialize};

/// Represents an audio track with its metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioTrack {
    pub id: String,
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub year: u32,
    pub track_number: u32,
    pub track_total: u32,
    pub duration: u32,
    pub bitrate: u32,
    pub sample_rate: u32,
    pub has_cover_art: bool,
    pub cover_path: Option<String>,
    pub file_size: u64,
    pub is_supported: bool,
}

/// Directory listing from iPod filesystem
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryInfo {
    pub path: String,
    pub is_directory: bool,
    pub file_count: usize,
    pub total_size: u64,
}

/// Read ID3 tags from an audio file
#[tauri::command]
pub fn read_tag(file_path: &str) -> Result<AudioTrack, String> {
    // Use std::fs to check file exists first
    let meta = std::fs::metadata(file_path)
        .map_err(|e| format!("Cannot access file '{}': {}", file_path, e))?;

    if !meta.is_file() {
        return Err(format!("'{}' is not a file", file_path));
    }

    // Try parsing with the id3 crate (supports MP3 ID3v2.2/2.3/2.4, AAC, etc.)
    match id3::Tag::read_from_path(file_path) {
        Ok(tag) => Ok(AudioTrack {
            id: uuid::Uuid::new_v4().to_string(),
            path: file_path.to_string(),
            title: tag.title().unwrap_or("").to_string(),
            artist: tag.artist().unwrap_or("").to_string(),
            album: tag.album().unwrap_or("").to_string(),
            genre: tag.genre().unwrap_or("").to_string(),
            year: tag.year().unwrap_or(0).max(0) as u32,
            track_number: tag.track().unwrap_or(0),
            track_total: tag.total_tracks().unwrap_or(0),
            duration: 0,   // Duration requires audio decoding — would use audiosniffer or ffprobe later
            bitrate: 0,    // Bitrate requires reading the audio stream
            sample_rate: 44100,
            has_cover_art: tag.pictures().next().is_some(),
            cover_path: None,
            file_size: meta.len(),
            is_supported: crate::devices::is_support_extension(file_path),
        }),
        Err(e) => {
            // If id3 crate fails, fall back to raw ID3 parsing
            parse_raw_tags(file_path)
                .ok_or_else(|| format!("Failed to read tags from '{}': {}", file_path, e))
        }
    }
}

/// List music files from a directory recursively
#[tauri::command]
pub fn list_music(directory: &str) -> Result<Vec<AudioTrack>, String> {
    use std::fs;

    let entries = fs::read_dir(directory)
        .map_err(|e| format!("Cannot read directory '{}': {}", directory, e))?;

    let mut tracks = Vec::new();

    for entry in entries {
        let Ok(entry) = entry else { continue };
        let path = entry.path();

        if path.is_dir() {
            // Recurse into subdirectories (skip iTunes library folders)
            let name = path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");
            if name == "iTunes" || name == "Apple" {
                continue;
            }
            // Recursively search subdirs for music
            match list_music(&path.to_string_lossy()) {
                Ok(sub_tracks) => tracks.extend(sub_tracks),
                Err(_) => continue,
            }
            continue;
        }

        let ext = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        if !crate::devices::is_support_extension(ext) {
            continue;
        }

        if let Ok(track) = read_tag(path.to_str().unwrap_or("")) {
            tracks.push(track);
        }
    }

    Ok(tracks)
}

/// Write ID3 tags to an audio file
#[tauri::command]
pub fn write_tag(
    file_path: &str,
    title: Option<&str>,
    artist: Option<&str>,
    album: Option<&str>,
    genre: Option<&str>,
    year: Option<u32>,
    _cover_path: Option<&str>,
) -> Result<(), String> {
    // Open existing tag or create new one
    let mut tag = id3::Tag::read_from_path(file_path)
        .map_err(|e| format!("Cannot open file '{}': {}", file_path, e))?;

    if let Some(t) = title { tag.set_title(t); }
    if let Some(a) = artist { tag.set_artist(a); }
    if let Some(al) = album { tag.set_album(al); }
    if let Some(g) = genre { tag.set_genre(g); }
    if let Some(y) = year { tag.set_year(y as i32); }

    // Handle cover art (would load image bytes here)
    // if let Some(cp) = _cover_path { ... load_image_and_set_picture(...) }

    tag.write_to_path(file_path, id3::Version::Id3v24)
        .map_err(|e| format!("Failed to save tags: {}", e))?;

    Ok(())
}

/// Fall-back raw ID3v2 parser when the id3 crate fails
fn parse_raw_tags(file_path: &str) -> Option<AudioTrack> {
    let content = std::fs::read(file_path)
        .ok()?;

    if content.len() < 10 || &content[0..3] != b"ID3" {
        return None;
    }

    let version = content[6];
    let _major = version; // ID3v2.2=2, 2.3=3, 2.4=4

    // Parse frame size (skip extended header if present)
    let mut offset = 6_usize;
    if content.len() > 10 && (content[5] & 0x40) != 0 {
        // Extended header present
        if content.len() > 16 {
            offset += (content[10] as usize) << 24 | (content[11] as usize) << 16 |
                      (content[12] as usize) << 8 | (content[13] as usize);
            // Size is sync-safe int
            let _ext_size: usize = ((content[10] as usize) << 21) |
                                   ((content[11] as usize) << 14) |
                                   ((content[12] as usize) << 7) |
                                   (content[13] as usize);
        }
    }

    let mut title = String::from("Unknown Title");
    let mut artist = String::from("Unknown Artist");
    let mut album = String::from("Unknown Album");
    let mut genre = String::new();

    while offset + 10 <= content.len() {
        let frame_id = std::str::from_utf8(&content[offset..offset+4]);
        let frame_id = match frame_id { Ok(s) => s, Err(_) => { offset += 1; continue; } };

        if frame_id.starts_with('\0') { break; } // Padding reached

        let frame_size_bytes = &content[offset+4..offset+8];
        // Sync-safe integer decode
        let frame_size: usize = (frame_size_bytes[0] as usize) << 21 |
                                (frame_size_bytes[1] as usize) << 14 |
                                (frame_size_bytes[2] as usize) << 7 |
                                (frame_size_bytes[3] as usize);

        if offset + 10 + frame_size > content.len() { break; }

        let value_start = offset + 10;
        let encoding = content[value_start];
        let value_end = content[value_start..value_start + frame_size]
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(frame_size.min(content.len() - value_start));

        let value = match encoding {
            0 | 3 => String::from_utf8_lossy(
                &content[value_start + 1 .. value_start + 1 + value_end]
            ).trim_end_matches('\0').to_string(),
            _ => String::new(),
        };

        match frame_id {
            "TIT2" if !value.is_empty() => title = value,
            "TPE1" if !value.is_empty() => artist = value,
            "TALB" if !value.is_empty() => album = value,
            "TCON" if !value.is_empty() => genre = value.trim_matches(|c| c == '(' || c == ')').to_string(),
            _ => {}
        }

        offset += 10 + frame_size;
    }

    Some(AudioTrack {
        id: uuid::Uuid::new_v4().to_string(),
        path: file_path.to_string(),
        title,
        artist,
        album,
        genre,
        year: 0,
        track_number: 0,
        track_total: 0,
        duration: 0,
        bitrate: 0,
        sample_rate: 44100,
        has_cover_art: false,
        cover_path: None,
        file_size: content.len() as u64,
        is_supported: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ext() {
        assert!(crate::devices::is_support_extension(".mp3"));
        assert!(crate::devices::is_support_extension(".m4a"));
        assert!(!crate::devices::is_support_extension(".exe"));

        // list_music passes a bare extension, read_tag a whole path.
        assert!(crate::devices::is_support_extension("mp3"));
        assert!(crate::devices::is_support_extension("/iPod_Control/Music/F00/song.MP3"));
        assert!(crate::devices::is_support_extension("C:\\iPod_Control\\Music\\F00\\song.flac"));
        assert!(!crate::devices::is_support_extension("/iPod_Control/Music/F00/song.exe"));
        assert!(!crate::devices::is_support_extension("/iPod_Control/Music/F00/notes"));
    }
}
