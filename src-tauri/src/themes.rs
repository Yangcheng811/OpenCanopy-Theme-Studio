use crate::icns::{self, ImageToneInfo};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

const RESERVED_NAMES: &[&str] = &[
    "goldengate",
    "syrah",
    "chardonnay",
    "tachibanasherry",
    "acidanthera",
    "auto",
];

#[derive(Debug, Error)]
pub enum ThemeError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Image/ICNS error: {0}")]
    Icns(#[from] icns::IcnsError),
    #[error("Invalid theme name: {0}")]
    InvalidName(String),
    #[error("Invalid theme folder: {0}")]
    InvalidFolder(String),
    #[error("Theme not found: {0}")]
    NotFound(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BackgroundMode {
    Auto,
    Light,
    Dark,
}

impl Default for BackgroundMode {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalThemeMeta {
    pub name: String,
    pub author: String,
    pub license: String,
    pub resolution: String,
    pub background_mode: BackgroundMode,
    pub sampled_hex: Option<String>,
    pub sampled_bgr0: Option<[u8; 4]>,
    pub sampled_is_light: bool,
    pub description: Option<String>,
    pub homepage: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeItem {
    pub id: String,
    pub title: String,
    pub picker_variant: String,
    pub category: String, // "builtin" | "custom"
    pub author: String,
    pub license: String,
    pub has_explicit_license: bool,
    pub resolution: String,
    pub icns_count: usize,
    pub has_flavour_icons: bool,
    pub background_mode: BackgroundMode,
    pub is_light_background: bool,
    pub background_hex: Option<String>,
    pub background_bgr0: [u8; 4],
    pub highlights: Vec<String>,
    pub homepage: Option<String>,
    pub local_dir: Option<String>,
    pub in_local_library: bool,
    pub preview_data_url: Option<String>,
    pub thumb_data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderInspection {
    pub folder_path: String,
    pub suggested_name: String,
    pub icns_count: usize,
    pub has_background: bool,
    pub has_flavour_icons: bool,
    pub skipped_efi_count: usize,
    pub license_name: Option<String>,
    pub tone: Option<ImageToneInfo>,
    pub preview_data_url: Option<String>,
}

pub fn local_library_dir() -> PathBuf {
    let base = dirs::data_local_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("OpenCanopyThemeStudio").join("themes")
}

pub fn validate_theme_name(raw: &str) -> Result<String, ThemeError> {
    let name = raw.trim();
    if name.is_empty() || name.len() > 48 {
        return Err(ThemeError::InvalidName(
            "Name must be 1-48 characters.".into(),
        ));
    }
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return Err(ThemeError::InvalidName(
            "Name must not contain path separators or '..'.".into(),
        ));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ' ')
    {
        return Err(ThemeError::InvalidName(
            "Use ASCII letters, numbers, spaces, '-' or '_' (OpenCore PickerVariant compatibility)."
                .into(),
        ));
    }
    let clean = name.replace(' ', "_");
    if RESERVED_NAMES.contains(&clean.to_lowercase().as_str()) {
        return Err(ThemeError::InvalidName(format!(
            "'{}' is reserved for built-in themes.",
            clean
        )));
    }
    Ok(clean)
}

pub fn is_safe_theme_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let lower = name.to_lowercase();
    // Strictly reject any EFI executable or driver!
    if lower.ends_with(".efi") || lower.ends_with(".kext") || lower.ends_with(".aml") {
        return false;
    }
    lower.ends_with(".icns")
        || lower == "license"
        || lower == "license.txt"
        || lower == "license.md"
        || lower == "credits.md"
        || lower == "credits.txt"
        || lower == "readme.md"
}

pub fn inspect_theme_folder(dir: &Path) -> Result<FolderInspection, ThemeError> {
    if !dir.is_dir() {
        return Err(ThemeError::InvalidFolder("Selected path is not a folder.".into()));
    }
    let mut icns_count = 0usize;
    let mut skipped_efi_count = 0usize;
    let mut has_background = false;
    let mut has_flavour_icons = false;
    let mut license_name: Option<String> = None;
    let mut bg_path: Option<PathBuf> = None;

    for entry in fs::read_dir(dir)?.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let fname = entry.file_name().to_string_lossy().to_string();
        let lower = fname.to_lowercase();
        if lower.ends_with(".efi") {
            skipped_efi_count += 1;
            continue;
        }
        if lower.ends_with(".icns") {
            icns_count += 1;
            if lower == "background.icns" {
                has_background = true;
                bg_path = Some(p.clone());
            }
            if lower == "apple.icns" || lower == "resetnvram.icns" {
                has_flavour_icons = true;
            }
        } else if lower.starts_with("license") {
            let text = fs::read_to_string(&p).unwrap_or_default();
            if text.contains("GNU GENERAL PUBLIC LICENSE") && text.contains("Version 3") {
                license_name = Some("GPL-3.0".into());
            } else if text.contains("MIT License") {
                license_name = Some("MIT".into());
            } else {
                license_name = Some("Included LICENSE".into());
            }
        }
    }

    if icns_count == 0 {
        return Err(ThemeError::InvalidFolder(
            "Folder contains no .icns files. Please pick an OpenCanopy theme directory.".into(),
        ));
    }

    let tone = bg_path.as_ref().and_then(|p| icns::sample_path_tone(p).ok());
    let preview_data_url = bg_path
        .as_ref()
        .and_then(|p| icns::render_preview_data_url(p, 960).ok());

    let raw_name = dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("MyTheme");
    let suggested_name: String = raw_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let suggested_name = if suggested_name.is_empty() || RESERVED_NAMES.contains(&suggested_name.to_lowercase().as_str()) {
        format!("{}_Custom", suggested_name)
    } else {
        suggested_name
    };

    Ok(FolderInspection {
        folder_path: dir.to_string_lossy().to_string(),
        suggested_name,
        icns_count,
        has_background,
        has_flavour_icons,
        skipped_efi_count,
        license_name,
        tone,
        preview_data_url,
    })
}

pub fn resolve_bg_decision(
    mode: &BackgroundMode,
    sampled_is_light: bool,
    sampled_bgr0: Option<[u8; 4]>,
) -> (bool, [u8; 4]) {
    match mode {
        BackgroundMode::Light => (true, sampled_bgr0.filter(|b| b != &[0, 0, 0, 0]).unwrap_or([0xFB, 0xF4, 0xEE, 0x00])),
        BackgroundMode::Dark => (false, [0x00, 0x00, 0x00, 0x00]),
        BackgroundMode::Auto => {
            if sampled_is_light {
                (true, sampled_bgr0.unwrap_or([0xFB, 0xF4, 0xEE, 0x00]))
            } else {
                (false, [0x00, 0x00, 0x00, 0x00])
            }
        }
    }
}

pub fn import_theme_folder(
    src_dir: &Path,
    requested_name: &str,
    bg_mode: BackgroundMode,
) -> Result<ThemeItem, ThemeError> {
    let insp = inspect_theme_folder(src_dir)?;
    let name = validate_theme_name(requested_name)?;
    let dst_dir = local_library_dir().join(&name);
    if dst_dir.exists() {
        fs::remove_dir_all(&dst_dir)?;
    }
    fs::create_dir_all(&dst_dir)?;

    let mut copied_icns = 0usize;
    for entry in fs::read_dir(src_dir)?.flatten() {
        let p = entry.path();
        if is_safe_theme_file(&p) {
            let fname = entry.file_name();
            fs::copy(&p, dst_dir.join(&fname))?;
            if fname.to_string_lossy().to_lowercase().ends_with(".icns") {
                copied_icns += 1;
            }
        }
    }

    if copied_icns == 0 {
        let _ = fs::remove_dir_all(&dst_dir);
        return Err(ThemeError::InvalidFolder("No valid .icns files copied.".into()));
    }

    // Generate cached preview.jpg if Background.icns exists
    let bg_icns = dst_dir.join("Background.icns");
    if bg_icns.is_file() {
        if let Ok(img) = icns::load_any_image(&bg_icns) {
            let (w, h) = (img.width(), img.height());
            let pw = w.min(1280);
            let ph = ((h as f64) * (pw as f64 / w.max(1) as f64)).round().max(1.0) as u32;
            let rgb = img
                .resize_exact(pw, ph, image::imageops::FilterType::Triangle)
                .to_rgb8();
            let mut buf = std::io::Cursor::new(Vec::new());
            if image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 88)
                .encode_image(&rgb)
                .is_ok()
            {
                let _ = fs::write(dst_dir.join("preview.jpg"), buf.into_inner());
            }
        }
    }

    let resolution = insp
        .tone
        .as_ref()
        .map(|t| format!("{}×{}", t.width, t.height))
        .unwrap_or_else(|| "Custom .icns".into());
    let meta = LocalThemeMeta {
        name: name.clone(),
        author: "User Custom".into(),
        license: insp.license_name.unwrap_or_else(|| "Unspecified".into()),
        resolution,
        background_mode: bg_mode,
        sampled_hex: insp.tone.as_ref().map(|t| t.hex_rgb.clone()),
        sampled_bgr0: insp.tone.as_ref().map(|t| t.bgr0),
        sampled_is_light: insp.tone.as_ref().map(|t| t.is_light).unwrap_or(false),
        description: Some(format!(
            "Imported OpenCanopy theme ({} .icns files).",
            copied_icns
        )),
        homepage: None,
    };
    fs::write(
        dst_dir.join("theme.json"),
        serde_json::to_string_pretty(&meta).unwrap_or_default(),
    )?;

    load_local_theme(&dst_dir)
}

/// One-click custom wallpaper theme builder: turns ANY PNG/JPG/WebP into a complete
/// OpenCanopy theme with proper `Background.icns` (`ic07` + `ic13`) and optional icon pack.
pub fn create_wallpaper_theme(
    source_image: &Path,
    requested_name: &str,
    target_w: u32,
    target_h: u32,
    crop_mode: &str,
    base_icon_pack: &str, // "none" | "sherry"
    bg_mode: BackgroundMode,
    builtin_resources_dir: &Path,
) -> Result<ThemeItem, ThemeError> {
    let name = validate_theme_name(requested_name)?;
    let dst_dir = local_library_dir().join(&name);
    if dst_dir.exists() {
        fs::remove_dir_all(&dst_dir)?;
    }
    fs::create_dir_all(&dst_dir)?;

    let tone = icns::build_wallpaper_icns(
        source_image,
        target_w,
        target_h,
        crop_mode,
        &dst_dir.join("Background.icns"),
        &dst_dir.join("preview.jpg"),
    )?;

    let mut license = "Personal / Custom".to_string();
    let mut desc = format!(
        "Custom wallpaper OpenCanopy theme ({}×{}, {}).",
        tone.width, tone.height, crop_mode
    );

    if base_icon_pack == "sherry" {
        let sherry_dir = builtin_resources_dir.join("TachibanaSherry");
        if sherry_dir.is_dir() {
            for entry in fs::read_dir(&sherry_dir)?.flatten() {
                let p = entry.path();
                let fname = entry.file_name().to_string_lossy().to_string();
                let lower = fname.to_lowercase();
                if lower == "background.icns" || lower == "preview.jpg" {
                    continue;
                }
                if is_safe_theme_file(&p) {
                    fs::copy(&p, dst_dir.join(&fname))?;
                }
            }
            license = "GPL-3.0 (Sherry icon pack)".into();
            desc = format!(
                "Custom wallpaper ({}×{}) paired with the Tachibana Sherry icon pack (GPL-3.0).",
                tone.width, tone.height
            );
        }
    }

    let meta = LocalThemeMeta {
        name: name.clone(),
        author: "Wallpaper Studio".into(),
        license,
        resolution: format!("{}×{} (HiDPI)", tone.width, tone.height),
        background_mode: bg_mode,
        sampled_hex: Some(tone.hex_rgb.clone()),
        sampled_bgr0: Some(tone.bgr0),
        sampled_is_light: tone.is_light,
        description: Some(desc),
        homepage: None,
    };
    fs::write(
        dst_dir.join("theme.json"),
        serde_json::to_string_pretty(&meta).unwrap_or_default(),
    )?;

    load_local_theme(&dst_dir)
}

pub fn update_local_theme_bg_mode(name: &str, mode: BackgroundMode) -> Result<ThemeItem, ThemeError> {
    let dir = local_library_dir().join(name);
    if !dir.is_dir() {
        return Err(ThemeError::NotFound(name.into()));
    }
    let meta_path = dir.join("theme.json");
    let mut meta: LocalThemeMeta = fs::read_to_string(&meta_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(LocalThemeMeta {
            name: name.into(),
            author: "User Custom".into(),
            license: "Unspecified".into(),
            resolution: "Custom".into(),
            background_mode: mode.clone(),
            sampled_hex: None,
            sampled_bgr0: None,
            sampled_is_light: false,
            description: None,
            homepage: None,
        });
    meta.background_mode = mode;
    fs::write(&meta_path, serde_json::to_string_pretty(&meta).unwrap_or_default())?;
    load_local_theme(&dir)
}

pub fn delete_local_theme(name: &str) -> Result<(), ThemeError> {
    let clean = validate_theme_name(name)?;
    let dir = local_library_dir().join(clean);
    if dir.is_dir() {
        fs::remove_dir_all(&dir)?;
    }
    Ok(())
}

fn load_local_theme(dir: &Path) -> Result<ThemeItem, ThemeError> {
    let name = dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| ThemeError::InvalidFolder("Invalid theme directory name".into()))?
        .to_string();

    let meta: Option<LocalThemeMeta> = fs::read_to_string(dir.join("theme.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());

    let mut icns_count = 0usize;
    let mut has_flavour_icons = false;
    for entry in fs::read_dir(dir)?.flatten() {
        let lower = entry.file_name().to_string_lossy().to_lowercase();
        if lower.ends_with(".icns") {
            icns_count += 1;
            if lower == "apple.icns" || lower == "resetnvram.icns" {
                has_flavour_icons = true;
            }
        }
    }

    let preview_src = if dir.join("preview.jpg").is_file() {
        Some(dir.join("preview.jpg"))
    } else if dir.join("Background.icns").is_file() {
        Some(dir.join("Background.icns"))
    } else {
        None
    };

    let preview_data_url = preview_src
        .as_ref()
        .and_then(|p| icns::render_preview_data_url(p, 1100).ok());
    let thumb_data_url = preview_src
        .as_ref()
        .and_then(|p| icns::render_preview_data_url(p, 240).ok());

    let bg_mode = meta.as_ref().map(|m| m.background_mode.clone()).unwrap_or_default();
    let sampled_is_light = meta.as_ref().map(|m| m.sampled_is_light).unwrap_or(false);
    let sampled_bgr0 = meta.as_ref().and_then(|m| m.sampled_bgr0);
    let (is_light, bgr0) = resolve_bg_decision(&bg_mode, sampled_is_light, sampled_bgr0);

    let license = meta
        .as_ref()
        .map(|m| m.license.clone())
        .unwrap_or_else(|| "Unspecified".into());
    let has_explicit_license = license != "Unspecified" && !license.is_empty();

    let mut highlights = Vec::new();
    if let Some(d) = meta.as_ref().and_then(|m| m.description.clone()) {
        highlights.push(d);
    }
    highlights.push(format!("Stored in local library ({} .icns files).", icns_count));

    Ok(ThemeItem {
        id: format!("custom:{}", name),
        title: name.clone(),
        picker_variant: format!(r"Custom\{}", name),
        category: "custom".into(),
        author: meta.as_ref().map(|m| m.author.clone()).unwrap_or_else(|| "User Custom".into()),
        license,
        has_explicit_license,
        resolution: meta.as_ref().map(|m| m.resolution.clone()).unwrap_or_else(|| "Custom".into()),
        icns_count,
        has_flavour_icons,
        background_mode: bg_mode,
        is_light_background: is_light,
        background_hex: meta.as_ref().and_then(|m| m.sampled_hex.clone()),
        background_bgr0: bgr0,
        highlights,
        homepage: meta.as_ref().and_then(|m| m.homepage.clone()),
        local_dir: Some(dir.to_string_lossy().to_string()),
        in_local_library: true,
        preview_data_url,
        thumb_data_url,
    })
}

pub fn list_all_themes(builtin_resources_dir: &Path, mounted_efi_root: Option<&Path>) -> Vec<ThemeItem> {
    let mut items = Vec::new();
    let mut seen_variants: HashSet<String> = HashSet::new();

    // 1. Built-in GoldenGate (Stock OpenCore Dark Theme)
    let gg_prev = builtin_resources_dir.join("GoldenGate").join("preview.jpg");
    items.push(ThemeItem {
        id: "builtin:GoldenGate".into(),
        title: "GoldenGate (Default)".into(),
        picker_variant: r"Acidanthera\GoldenGate".into(),
        category: "builtin".into(),
        author: "Acidanthera".into(),
        license: "BSD-3-Clause".into(),
        has_explicit_license: true,
        resolution: "3840×2160 (4K HiDPI)".into(),
        icns_count: 26,
        has_flavour_icons: false,
        background_mode: BackgroundMode::Dark,
        is_light_background: false,
        background_hex: Some("#000000".into()),
        background_bgr0: [0x00, 0x00, 0x00, 0x00],
        highlights: vec![
            "Official Acidanthera OpenCore OpenCanopy default dark theme.".into(),
            "Restores dark DefaultBackgroundColor (00000000) with crisp white boot labels.".into(),
        ],
        homepage: Some("https://github.com/acidanthera/OcBinaryData".into()),
        local_dir: None,
        in_local_library: false,
        preview_data_url: icns::render_preview_data_url(&gg_prev, 1100).ok(),
        thumb_data_url: icns::render_preview_data_url(&gg_prev, 240).ok(),
    });
    seen_variants.insert(r"acidanthera\goldengate".into());

    // 2. Built-in Tachibana Sherry (2560x1600 HiDPI Anime Theme, GPL-3.0)
    let sherry_dir = builtin_resources_dir.join("TachibanaSherry");
    let sherry_prev = sherry_dir.join("preview.jpg");
    items.push(ThemeItem {
        id: "builtin:TachibanaSherry".into(),
        title: "Tachibana Sherry (橘雪莉)".into(),
        picker_variant: r"Custom\TachibanaSherry".into(),
        category: "builtin".into(),
        author: "Yangcheng811 · upstream: ylhcq".into(),
        license: "GPL-3.0".into(),
        has_explicit_license: true,
        resolution: "2560×1600 (16:10 HiDPI)".into(),
        icns_count: 29,
        has_flavour_icons: true,
        background_mode: BackgroundMode::Light,
        is_light_background: true,
        background_hex: Some("#EEF4FB".into()),
        background_bgr0: [0xFB, 0xF4, 0xEE, 0x00],
        highlights: vec![
            "Ported from Tachibana_Sherry_Fedora_Grub_theme (GNOME-Look #2369430) under GPL-3.0.".into(),
            "Native 2560×1600 16:10 HiDPI macOS adaptation with 29 themed .icns icons (incl. Apple.icns & ResetNVRAM.icns).".into(),
            "Automatically sets DefaultBackgroundColor to #EEF4FB for crisp dark labels.".into(),
            "Character: Tachibana Sherry from Mahou Shoujo no Majo Saiban, © Acacia.".into(),
        ],
        homepage: Some("https://github.com/Yangcheng811/Tachibana-Sherry-OpenCore-Theme".into()),
        local_dir: Some(sherry_dir.to_string_lossy().to_string()),
        in_local_library: false,
        preview_data_url: icns::render_preview_data_url(&sherry_prev, 1100).ok(),
        thumb_data_url: icns::render_preview_data_url(&sherry_prev, 240).ok(),
    });
    seen_variants.insert(r"custom\tachibanasherry".into());

    // 3. Local User Theme Library
    let lib_dir = local_library_dir();
    if let Ok(rd) = fs::read_dir(&lib_dir) {
        let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        dirs.sort();
        for d in dirs {
            if let Ok(item) = load_local_theme(&d) {
                seen_variants.insert(item.picker_variant.to_lowercase());
                items.push(item);
            }
        }
    }

    // 4. Discover additional custom themes already installed on the currently mounted EFI
    if let Some(efi_root) = mounted_efi_root {
        let custom_dir = efi_root
            .join("EFI")
            .join("OC")
            .join("Resources")
            .join("Image")
            .join("Custom");
        if let Ok(rd) = fs::read_dir(&custom_dir) {
            let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
            dirs.sort();
            for d in dirs {
                let Some(name) = d.file_name().and_then(|n| n.to_str()) else { continue };
                let variant_key = format!(r"custom\{}", name.to_lowercase());
                if seen_variants.contains(&variant_key) {
                    continue;
                }
                if let Ok(insp) = inspect_theme_folder(&d) {
                    let is_light = insp.tone.as_ref().map(|t| t.is_light).unwrap_or(false);
                    let bgr0 = insp.tone.as_ref().map(|t| t.bgr0).unwrap_or([0, 0, 0, 0]);
                    let thumb = d.join("Background.icns");
                    let thumb_url = if thumb.is_file() {
                        icns::render_preview_data_url(&thumb, 240).ok()
                    } else {
                        None
                    };
                    items.push(ThemeItem {
                        id: format!("efi:{}", name),
                        title: name.to_string(),
                        picker_variant: format!(r"Custom\{}", name),
                        category: "custom".into(),
                        author: "Installed on EFI".into(),
                        license: insp.license_name.clone().unwrap_or_else(|| "Unspecified".into()),
                        has_explicit_license: insp.license_name.is_some(),
                        resolution: insp
                            .tone
                            .as_ref()
                            .map(|t| format!("{}×{}", t.width, t.height))
                            .unwrap_or_else(|| "EFI Custom".into()),
                        icns_count: insp.icns_count,
                        has_flavour_icons: insp.has_flavour_icons,
                        background_mode: BackgroundMode::Auto,
                        is_light_background: is_light,
                        background_hex: insp.tone.as_ref().map(|t| t.hex_rgb.clone()),
                        background_bgr0: bgr0,
                        highlights: vec![format!(
                            "Detected directly in EFI/OC/Resources/Image/Custom/{} ({} .icns files).",
                            name, insp.icns_count
                        )],
                        homepage: None,
                        local_dir: Some(d.to_string_lossy().to_string()),
                        in_local_library: false,
                        preview_data_url: insp.preview_data_url,
                        thumb_data_url: thumb_url,
                    });
                    seen_variants.insert(variant_key);
                }
            }
        }
    }

    items
}
