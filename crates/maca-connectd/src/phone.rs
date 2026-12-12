use maca_connect_proto::{LocalFileDetail, LocalFilesResponse};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs,
    path::Path,
};

pub fn token_tag_8(token: &str) -> [u8; 8] {
    let digest = Sha256::digest(token.as_bytes());
    let mut out = [0u8; 8];
    out.copy_from_slice(&digest[..8]);
    out
}

pub fn split_udp_packet(packet: &[u8]) -> Option<([u8; 8], &[u8])> {
    if packet.len() < 10 {
        return None;
    }
    let mut tag = [0u8; 8];
    tag.copy_from_slice(&packet[..8]);
    Some((tag, &packet[8..]))
}

pub fn is_image_filename(name: &str) -> bool {
    let ext = Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "gif" | "bmp")
}

pub fn mime_for_filename(name: &str) -> &'static str {
    let ext = Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

pub fn collect_local_files(
    shared_map: &HashMap<String, String>,
    incoming_dir: &Path,
) -> LocalFilesResponse {
    let mut shared = Vec::new();
    for (name, path) in shared_map {
        if let Ok(meta) = fs::metadata(path) {
            if meta.is_file() {
                shared.push(LocalFileDetail {
                    name: name.clone(),
                    path: path.clone(),
                    size_bytes: meta.len(),
                    is_image: is_image_filename(name),
                    direction: "shared".to_string(),
                });
            }
        }
    }
    shared.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    let mut incoming_raw = Vec::new();
    if let Ok(entries) = fs::read_dir(incoming_dir) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if !meta.is_file() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".maca_part") {
                    continue;
                }
                let mtime = meta.modified().ok();
                incoming_raw.push((
                    mtime,
                    LocalFileDetail {
                        is_image: is_image_filename(&name),
                        name,
                        path: entry.path().to_string_lossy().to_string(),
                        size_bytes: meta.len(),
                        direction: "incoming".to_string(),
                    },
                ));
            }
        }
    }
    incoming_raw.sort_by(|a, b| b.0.cmp(&a.0));
    let incoming = incoming_raw.into_iter().take(60).map(|(_, f)| f).collect();

    LocalFilesResponse { shared, incoming }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_udp_packet_and_token_tag() {
        let tag = token_tag_8("secret-device-token");
        let mut pkt = Vec::from(tag);
        pkt.extend_from_slice(&[0x01, 0x00, 0x05, 0xFF, 0xFE]);
        let (parsed_tag, payload) = split_udp_packet(&pkt).unwrap();
        assert_eq!(parsed_tag, tag);
        assert_eq!(payload, &[0x01, 0x00, 0x05, 0xFF, 0xFE]);
        assert!(split_udp_packet(&[0x00; 9]).is_none());
    }

    #[test]
    fn detects_image_extensions_and_mimes() {
        assert!(is_image_filename("IMG_2026.JPG"));
        assert!(is_image_filename("captura.webp"));
        assert!(!is_image_filename("documento.pdf"));
        assert_eq!(mime_for_filename("foto.png"), "image/png");
        assert_eq!(mime_for_filename("archivo.bin"), "application/octet-stream");
    }
}
