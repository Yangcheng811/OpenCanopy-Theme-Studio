use chrono::Local;
use plist::{Dictionary, Value};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use thiserror::Error;

pub const APPLE_VENDOR_NVRAM_GUID: &str = "4D1EDE05-38C7-4A6A-9CC6-4BCCA8B38C14";
pub const OC_VENDOR_NVRAM_GUID: &str = "4D1FDA02-38C7-4A6A-9CC6-4BCCA8B30102";
pub const OC_ATTR_USE_FLAVOUR_ICON: i64 = 0x80; // 128
pub const OC_DEFAULT_PICKER_ATTRIBUTES: i64 = 17; // 0x11

#[derive(Debug, Error)]
pub enum PlistOpsError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Plist parse/serialize error: {0}")]
    Plist(#[from] plist::Error),
    #[error("config.plist root must be a dictionary")]
    NotDictionary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigThemeState {
    pub picker_mode: String,
    pub picker_variant: String,
    pub picker_attributes: i64,
    pub default_bg_hex: Option<String>,
    pub is_light_bg: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupEntry {
    pub id: String,
    pub label: String,
    pub created_at: String,
    pub plist_path: String,
    pub picker_variant: String,
    pub size_bytes: u64,
}

pub fn read_config_theme_state(bytes: &[u8]) -> Result<ConfigThemeState, PlistOpsError> {
    let val = Value::from_reader(Cursor::new(bytes))?;
    let root = val.as_dictionary().ok_or(PlistOpsError::NotDictionary)?;

    let boot = root
        .get("Misc")
        .and_then(|v| v.as_dictionary())
        .and_then(|m| m.get("Boot"))
        .and_then(|v| v.as_dictionary());

    let picker_mode = boot
        .and_then(|b| b.get("PickerMode"))
        .and_then(|v| v.as_string())
        .unwrap_or("Builtin")
        .to_string();

    let picker_variant = boot
        .and_then(|b| b.get("PickerVariant"))
        .and_then(|v| v.as_string())
        .unwrap_or("Auto")
        .to_string();

    let picker_attributes = boot
        .and_then(|b| b.get("PickerAttributes"))
        .and_then(|v| v.as_signed_integer())
        .unwrap_or(OC_DEFAULT_PICKER_ATTRIBUTES);

    let nv_add = root
        .get("NVRAM")
        .and_then(|v| v.as_dictionary())
        .and_then(|n| n.get("Add"))
        .and_then(|v| v.as_dictionary());

    // OpenCore prioritizes 4D1FDA02-...:background-color and falls back to
    // 4D1EDE05-...:DefaultBackgroundColor only when the former is absent.
    let oc_bg_data = nv_add
        .and_then(|a| a.get(OC_VENDOR_NVRAM_GUID))
        .and_then(|v| v.as_dictionary())
        .and_then(|g| g.get("background-color"))
        .and_then(|v| v.as_data())
        .filter(|d| d.len() >= 3);

    let apple_bg_data = nv_add
        .and_then(|a| a.get(APPLE_VENDOR_NVRAM_GUID))
        .and_then(|v| v.as_dictionary())
        .and_then(|g| g.get("DefaultBackgroundColor"))
        .and_then(|v| v.as_data())
        .filter(|d| d.len() >= 3);

    let bg_data = oc_bg_data.or(apple_bg_data);

    let (default_bg_hex, is_light_bg) = if let Some(d) = bg_data {
        // BGR0 format
        let b = d[0];
        let g = d[1];
        let r = d[2];
        let luma = (0.2126 * r as f64 + 0.7152 * g as f64 + 0.0722 * b as f64) / 255.0;
        (Some(format!("#{:02X}{:02X}{:02X}", r, g, b)), luma >= 0.50)
    } else {
        (None, false)
    };

    Ok(ConfigThemeState {
        picker_mode,
        picker_variant,
        picker_attributes,
        default_bg_hex,
        is_light_bg,
    })
}

/// Safely patches ONLY theme-related keys in `config.plist`, leaving SMBIOS, ACPI, Kernel,
/// Booter, DeviceProperties, and UEFI entries 100% untouched.
pub fn patch_config_plist_bytes(
    old_bytes: &[u8],
    picker_variant: &str,
    enable_flavour_icons: bool,
    bg_bgr0: [u8; 4],
) -> Result<Vec<u8>, PlistOpsError> {
    let mut val = Value::from_reader(Cursor::new(old_bytes))?;
    let root = val.as_dictionary_mut().ok_or(PlistOpsError::NotDictionary)?;

    // 1. Misc -> Boot
    let misc = ensure_dict(root, "Misc");
    let boot = ensure_dict(misc, "Boot");
    boot.insert("PickerMode".into(), Value::String("External".into()));
    boot.insert("PickerVariant".into(), Value::String(picker_variant.into()));

    let old_attrs = boot
        .get("PickerAttributes")
        .and_then(|v| v.as_signed_integer())
        .unwrap_or(OC_DEFAULT_PICKER_ATTRIBUTES);
    let new_attrs = if enable_flavour_icons {
        old_attrs | OC_ATTR_USE_FLAVOUR_ICON
    } else {
        old_attrs
    };
    boot.insert("PickerAttributes".into(), Value::Integer(new_attrs.into()));

    // 2. NVRAM -> Add: sync both 4D1EDE05:DefaultBackgroundColor and 4D1FDA02:background-color
    // OpenCore 1.0.x prefers 4D1FDA02:background-color over 4D1EDE05:DefaultBackgroundColor,
    // so writing both prevents a stale 00000000 background-color from forcing white labels.
    let nvram = ensure_dict(root, "NVRAM");
    let nv_add = ensure_dict(nvram, "Add");
    let apple_add = ensure_dict(nv_add, APPLE_VENDOR_NVRAM_GUID);
    apple_add.insert("DefaultBackgroundColor".into(), Value::Data(bg_bgr0.to_vec()));
    let oc_add = ensure_dict(nv_add, OC_VENDOR_NVRAM_GUID);
    oc_add.insert("background-color".into(), Value::Data(bg_bgr0.to_vec()));

    // 3. NVRAM -> Delete: ensure both keys are cleared on reboot so updated NVRAM values take effect
    let nv_del = ensure_dict(nvram, "Delete");
    ensure_delete_entry(nv_del, APPLE_VENDOR_NVRAM_GUID, "DefaultBackgroundColor");
    ensure_delete_entry(nv_del, OC_VENDOR_NVRAM_GUID, "background-color");

    let mut out = Vec::new();
    val.to_writer_xml(&mut out)?;
    // Roundtrip sanity verification
    let _ = Value::from_reader(Cursor::new(&out))?;
    Ok(out)
}

fn ensure_delete_entry(nv_del: &mut Dictionary, guid: &str, key_name: &str) {
    let mut del_arr = nv_del
        .get(guid)
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let already = del_arr.iter().any(|v| v.as_string() == Some(key_name));
    if !already {
        del_arr.push(Value::String(key_name.to_string()));
    }
    nv_del.insert(guid.to_string(), Value::Array(del_arr));
}

fn ensure_dict<'a>(parent: &'a mut Dictionary, key: &str) -> &'a mut Dictionary {
    let needs_init = !matches!(parent.get(key), Some(Value::Dictionary(_)));
    if needs_init {
        parent.insert(key.to_string(), Value::Dictionary(Dictionary::new()));
    }
    parent.get_mut(key).unwrap().as_dictionary_mut().unwrap()
}

pub fn backups_root_dir() -> PathBuf {
    if let Ok(override_dir) = std::env::var("OCTS_BACKUPS_DIR") {
        if !override_dir.trim().is_empty() {
            return PathBuf::from(override_dir);
        }
    }
    let docs = dirs::document_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    docs.join("OpenCanopy Theme Studio Backups")
}

pub fn create_backup(config_bytes: &[u8], device_label: &str) -> Result<BackupEntry, PlistOpsError> {
    let root = backups_root_dir();
    let ts = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let safe_label: String = device_label
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let dir_name = format!("{}-{}", ts, safe_label);
    let dir = root.join(&dir_name);
    fs::create_dir_all(&dir)?;
    let plist_path = dir.join("config.plist");
    fs::write(&plist_path, config_bytes)?;

    let state = read_config_theme_state(config_bytes).ok();
    Ok(BackupEntry {
        id: dir_name.clone(),
        label: device_label.to_string(),
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        plist_path: plist_path.to_string_lossy().to_string(),
        picker_variant: state
            .map(|s| s.picker_variant)
            .unwrap_or_else(|| "Unknown".into()),
        size_bytes: config_bytes.len() as u64,
    })
}

pub fn list_backups() -> Vec<BackupEntry> {
    let root = backups_root_dir();
    let Ok(rd) = fs::read_dir(&root) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let plist_path = path.join("config.plist");
        if !plist_path.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let bytes = fs::read(&plist_path).unwrap_or_default();
        let state = read_config_theme_state(&bytes).ok();
        let created_at = if name.len() >= 15 {
            format!(
                "{}-{}-{} {}:{}:{}",
                &name[0..4],
                &name[4..6],
                &name[6..8],
                &name[9..11],
                &name[11..13],
                &name[13..15]
            )
        } else {
            name.clone()
        };
        let label = name
            .split_once('-')
            .map(|(_, r)| r.to_string())
            .unwrap_or_else(|| name.clone());

        entries.push(BackupEntry {
            id: name,
            label,
            created_at,
            plist_path: plist_path.to_string_lossy().to_string(),
            picker_variant: state
                .map(|s| s.picker_variant)
                .unwrap_or_else(|| "Unknown".into()),
            size_bytes: bytes.len() as u64,
        });
    }
    entries.sort_by(|a, b| b.id.cmp(&a.id));
    entries
}

pub fn validate_plist_path(path: &Path) -> Result<(), PlistOpsError> {
    let bytes = fs::read(path)?;
    let _ = read_config_theme_state(&bytes)?;
    Ok(())
}
