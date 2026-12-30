pub mod efi;
pub mod icns;
pub mod plist_ops;
pub mod themes;

use efi::{EfiTarget, InstallResult};
use icns::ImageToneInfo;
use plist_ops::BackupEntry;
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::Manager;
use themes::{BackgroundMode, FolderInspection, ThemeItem};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub os: String,
    pub arch: String,
    pub backups_dir: String,
    pub library_dir: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageInspection {
    pub path: String,
    pub suggested_name: String,
    pub tone: ImageToneInfo,
    pub preview_data_url: String,
}

fn resolve_builtin_themes_dir(app: &tauri::AppHandle) -> PathBuf {
    if let Ok(res_dir) = app.path().resource_dir() {
        let p = res_dir.join("resources").join("themes");
        if p.is_dir() {
            return p;
        }
        let p2 = res_dir.join("themes");
        if p2.is_dir() {
            return p2;
        }
    }
    // Development fallback relative to CARGO_MANIFEST_DIR
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("resources")
        .join("themes");
    dev
}

#[tauri::command]
fn get_app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        backups_dir: plist_ops::backups_root_dir().to_string_lossy().to_string(),
        library_dir: themes::local_library_dir().to_string_lossy().to_string(),
    }
}

#[tauri::command]
fn list_efi_targets() -> Vec<EfiTarget> {
    efi::platform::list_efi_partitions()
}

#[tauri::command]
fn inspect_efi_folder(path: String) -> Result<EfiTarget, String> {
    efi::inspect_custom_efi_folder(Path::new(&path)).map_err(|e| e.to_string())
}

#[tauri::command]
fn mount_efi_partition(app: tauri::AppHandle, device: String) -> Result<String, String> {
    let res = efi::platform::mount_efi(&device).map_err(|e| e.to_string());
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_focus();
    }
    res
}

#[tauri::command]
fn unmount_efi_partition(app: tauri::AppHandle, device: String) -> Result<(), String> {
    let res = efi::platform::unmount_efi(&device).map_err(|e| e.to_string());
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_focus();
    }
    res
}

#[tauri::command]
fn list_themes(app: tauri::AppHandle, mounted_efi_root: Option<String>) -> Vec<ThemeItem> {
    let builtin = resolve_builtin_themes_dir(&app);
    let efi_path = mounted_efi_root.as_deref().map(Path::new);
    themes::list_all_themes(&builtin, efi_path)
}

#[tauri::command]
fn inspect_theme_folder(path: String) -> Result<FolderInspection, String> {
    themes::inspect_theme_folder(Path::new(&path)).map_err(|e| e.to_string())
}

#[tauri::command]
fn import_theme_folder(
    path: String,
    name: String,
    background_mode: BackgroundMode,
) -> Result<ThemeItem, String> {
    themes::import_theme_folder(Path::new(&path), &name, background_mode).map_err(|e| e.to_string())
}

#[tauri::command]
fn inspect_wallpaper_image(path: String) -> Result<ImageInspection, String> {
    let p = Path::new(&path);
    let tone = icns::sample_path_tone(p).map_err(|e| e.to_string())?;
    let preview_data_url = icns::render_preview_data_url(p, 960).map_err(|e| e.to_string())?;
    let raw = p
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("MyWallpaper");
    let clean: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .take(36)
        .collect();
    let suggested_name = if clean.trim_matches('_').is_empty() {
        "MyWallpaper".into()
    } else {
        clean
    };
    Ok(ImageInspection {
        path,
        suggested_name,
        tone,
        preview_data_url,
    })
}

#[tauri::command]
fn create_wallpaper_theme(
    app: tauri::AppHandle,
    source_image: String,
    name: String,
    target_width: u32,
    target_height: u32,
    crop_mode: String,
    base_icon_pack: String,
    background_mode: BackgroundMode,
) -> Result<ThemeItem, String> {
    let builtin = resolve_builtin_themes_dir(&app);
    themes::create_wallpaper_theme(
        Path::new(&source_image),
        &name,
        target_width,
        target_height,
        &crop_mode,
        &base_icon_pack,
        background_mode,
        &builtin,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn update_theme_bg_mode(name: String, background_mode: BackgroundMode) -> Result<ThemeItem, String> {
    themes::update_local_theme_bg_mode(&name, background_mode).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_custom_theme(name: String) -> Result<(), String> {
    themes::delete_local_theme(&name).map_err(|e| e.to_string())
}

#[tauri::command]
fn apply_theme(
    app: tauri::AppHandle,
    target: EfiTarget,
    theme: ThemeItem,
) -> Result<InstallResult, String> {
    let src_dir = theme.local_dir.as_deref().map(Path::new);
    let res = efi::platform::install_theme_to_target(
        &target,
        src_dir,
        &theme.picker_variant,
        theme.has_flavour_icons,
        theme.background_bgr0,
    )
    .map_err(|e| e.to_string());
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_focus();
    }
    res
}

#[tauri::command]
fn list_backups() -> Vec<BackupEntry> {
    plist_ops::list_backups()
}

#[tauri::command]
fn restore_backup(
    app: tauri::AppHandle,
    target: EfiTarget,
    backup_plist_path: String,
) -> Result<BackupEntry, String> {
    let res = efi::platform::restore_backup_to_target(&target, Path::new(&backup_plist_path))
        .map_err(|e| e.to_string());
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_focus();
    }
    res
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            list_efi_targets,
            inspect_efi_folder,
            mount_efi_partition,
            unmount_efi_partition,
            list_themes,
            inspect_theme_folder,
            import_theme_folder,
            inspect_wallpaper_image,
            create_wallpaper_theme,
            update_theme_bg_mode,
            delete_custom_theme,
            apply_theme,
            list_backups,
            restore_backup,
        ])
        .run(tauri::generate_context!())
        .expect("error while running OpenCanopy Theme Studio");
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use std::fs;
    use tempfile::tempdir;

    const SAMPLE_CONFIG: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Misc</key>
    <dict>
        <key>Boot</key>
        <dict>
            <key>PickerAttributes</key>
            <integer>17</integer>
            <key>PickerMode</key>
            <string>External</string>
            <key>PickerVariant</key>
            <string>Acidanthera\GoldenGate</string>
        </dict>
    </dict>
    <key>NVRAM</key>
    <dict>
        <key>Add</key>
        <dict>
            <key>4D1EDE05-38C7-4A6A-9CC6-4BCCA8B38C14</key>
            <dict>
                <key>UIScale</key>
                <data>Ag==</data>
            </dict>
        </dict>
        <key>Delete</key>
        <dict>
            <key>4D1EDE05-38C7-4A6A-9CC6-4BCCA8B38C14</key>
            <array>
                <string>UIScale</string>
            </array>
        </dict>
    </dict>
    <key>PlatformInfo</key>
    <dict>
        <key>Generic</key>
        <dict>
            <key>MLB</key>
            <string>TEST-MLB-UNCHANGED</string>
            <key>SystemSerialNumber</key>
            <string>TEST-SERIAL-123</string>
        </dict>
    </dict>
</dict>
</plist>"#;

    #[test]
    fn test_plist_patch_preserves_smbios_and_updates_theme() {
        let patched = plist_ops::patch_config_plist_bytes(
            SAMPLE_CONFIG.as_bytes(),
            r"Custom\TachibanaSherry",
            true,
            [0xFB, 0xF4, 0xEE, 0x00],
        )
        .expect("patch failed");

        let state = plist_ops::read_config_theme_state(&patched).expect("read failed");
        assert_eq!(state.picker_mode, "External");
        assert_eq!(state.picker_variant, r"Custom\TachibanaSherry");
        assert_eq!(state.picker_attributes, 145);
        assert_eq!(state.default_bg_hex.as_deref(), Some("#EEF4FB"));
        assert!(state.is_light_bg);

        // Verify SMBIOS untouched and NVRAM Delete includes both DefaultBackgroundColor and background-color
        let xml = String::from_utf8(patched).unwrap();
        assert!(xml.contains("TEST-MLB-UNCHANGED"));
        assert!(xml.contains("TEST-SERIAL-123"));
        assert!(xml.contains("<string>DefaultBackgroundColor</string>"));
        assert!(xml.contains("<string>background-color</string>"));
        assert!(xml.contains(plist_ops::OC_VENDOR_NVRAM_GUID));
    }

    #[test]
    fn test_plist_patch_overrides_oc_vendor_background_color_and_read_precedence() {
        let config_with_oc_bg = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Misc</key>
    <dict>
        <key>Boot</key>
        <dict>
            <key>PickerAttributes</key>
            <integer>17</integer>
            <key>PickerMode</key>
            <string>External</string>
            <key>PickerVariant</key>
            <string>Custom\TachibanaSherry</string>
        </dict>
    </dict>
    <key>NVRAM</key>
    <dict>
        <key>Add</key>
        <dict>
            <key>4D1EDE05-38C7-4A6A-9CC6-4BCCA8B38C14</key>
            <dict>
                <key>DefaultBackgroundColor</key>
                <data>+/TuAA==</data>
            </dict>
            <key>4D1FDA02-38C7-4A6A-9CC6-4BCCA8B30102</key>
            <dict>
                <key>background-color</key>
                <data>AAAAAA==</data>
            </dict>
        </dict>
        <key>Delete</key>
        <dict>
            <key>4D1EDE05-38C7-4A6A-9CC6-4BCCA8B38C14</key>
            <array>
                <string>DefaultBackgroundColor</string>
            </array>
            <key>4D1FDA02-38C7-4A6A-9CC6-4BCCA8B30102</key>
            <array>
                <string>rtc-blacklist</string>
            </array>
        </dict>
    </dict>
</dict>
</plist>"#;

        // Before patching, OpenCore reads 4D1FDA02:background-color (00000000) first -> dark background!
        let before = plist_ops::read_config_theme_state(config_with_oc_bg.as_bytes())
            .expect("read before failed");
        assert_eq!(before.default_bg_hex.as_deref(), Some("#000000"));
        assert!(!before.is_light_bg);

        // After patching with #EEF4FB (BGR0: FB F4 EE 00), both GUIDs must be updated and in Delete.
        let patched = plist_ops::patch_config_plist_bytes(
            config_with_oc_bg.as_bytes(),
            r"Custom\TachibanaSherry",
            true,
            [0xFB, 0xF4, 0xEE, 0x00],
        )
        .expect("patch failed");

        let after = plist_ops::read_config_theme_state(&patched).expect("read after failed");
        assert_eq!(after.default_bg_hex.as_deref(), Some("#EEF4FB"));
        assert!(after.is_light_bg);

        let val = plist::Value::from_reader(std::io::Cursor::new(&patched)).unwrap();
        let root = val.as_dictionary().unwrap();
        let nvram = root.get("NVRAM").unwrap().as_dictionary().unwrap();
        let add = nvram.get("Add").unwrap().as_dictionary().unwrap();
        let del = nvram.get("Delete").unwrap().as_dictionary().unwrap();

        let apple_val = add
            .get(plist_ops::APPLE_VENDOR_NVRAM_GUID)
            .unwrap()
            .as_dictionary()
            .unwrap()
            .get("DefaultBackgroundColor")
            .unwrap()
            .as_data()
            .unwrap();
        let oc_val = add
            .get(plist_ops::OC_VENDOR_NVRAM_GUID)
            .unwrap()
            .as_dictionary()
            .unwrap()
            .get("background-color")
            .unwrap()
            .as_data()
            .unwrap();
        assert_eq!(apple_val, &[0xFB, 0xF4, 0xEE, 0x00]);
        assert_eq!(oc_val, &[0xFB, 0xF4, 0xEE, 0x00]);

        let apple_del = del
            .get(plist_ops::APPLE_VENDOR_NVRAM_GUID)
            .unwrap()
            .as_array()
            .unwrap();
        let oc_del = del
            .get(plist_ops::OC_VENDOR_NVRAM_GUID)
            .unwrap()
            .as_array()
            .unwrap();
        assert!(apple_del
            .iter()
            .any(|v| v.as_string() == Some("DefaultBackgroundColor")));
        assert!(oc_del
            .iter()
            .any(|v| v.as_string() == Some("background-color")));
        assert!(oc_del
            .iter()
            .any(|v| v.as_string() == Some("rtc-blacklist")));

        // Verify idempotency: patching again should not duplicate Delete entries
        let patched_twice = plist_ops::patch_config_plist_bytes(
            &patched,
            r"Custom\TachibanaSherry",
            true,
            [0xFB, 0xF4, 0xEE, 0x00],
        )
        .expect("second patch failed");
        let val2 = plist::Value::from_reader(std::io::Cursor::new(&patched_twice)).unwrap();
        let oc_del2 = val2
            .as_dictionary()
            .unwrap()
            .get("NVRAM")
            .unwrap()
            .as_dictionary()
            .unwrap()
            .get("Delete")
            .unwrap()
            .as_dictionary()
            .unwrap()
            .get(plist_ops::OC_VENDOR_NVRAM_GUID)
            .unwrap()
            .as_array()
            .unwrap();
        assert_eq!(
            oc_del2
                .iter()
                .filter(|v| v.as_string() == Some("background-color"))
                .count(),
            1
        );
    }

    #[test]
    fn test_icns_roundtrip_and_wallpaper_builder() {
        let tmp = tempdir().unwrap();
        let src_png = tmp.path().join("sky.png");
        let img = RgbaImage::from_pixel(640, 400, Rgba([238, 244, 251, 255]));
        img.save(&src_png).unwrap();

        let dst_icns = tmp.path().join("Background.icns");
        let dst_prev = tmp.path().join("preview.jpg");
        let tone = icns::build_wallpaper_icns(&src_png, 320, 200, "cover", &dst_icns, &dst_prev)
            .expect("build_wallpaper_icns failed");
        assert_eq!(tone.width, 320);
        assert_eq!(tone.height, 200);
        assert!(tone.is_light);
        assert_eq!(tone.hex_rgb, "#EEF4FB");
        assert_eq!(tone.bgr0, [0xFB, 0xF4, 0xEE, 0x00]);
        assert!(dst_icns.is_file());
        assert!(dst_prev.is_file());

        // Roundtrip extract
        let decoded = icns::load_any_image(&dst_icns).expect("extract icns failed");
        assert_eq!(decoded.width(), 320);
        assert_eq!(decoded.height(), 200);
    }

    #[test]
    fn test_efi_install_rejects_efi_files_and_restores_backup() {
        let tmp = tempdir().unwrap();
        std::env::set_var("OCTS_BACKUPS_DIR", tmp.path().join("backups"));
        let fake_efi = tmp.path().join("fake_efi");
        let oc = fake_efi.join("EFI").join("OC");
        fs::create_dir_all(&oc).unwrap();
        fs::write(oc.join("config.plist"), SAMPLE_CONFIG).unwrap();

        let src_theme = tmp.path().join("my_theme");
        fs::create_dir_all(&src_theme).unwrap();
        // Put 1 valid icns + 1 forbidden .efi file
        let img = RgbaImage::from_pixel(128, 128, Rgba([20, 30, 50, 255]));
        let src_png = tmp.path().join("dark.png");
        img.save(&src_png).unwrap();
        icns::build_wallpaper_icns(
            &src_png,
            128,
            128,
            "cover",
            &src_theme.join("Background.icns"),
            &tmp.path().join("p.jpg"),
        )
        .unwrap();
        fs::write(src_theme.join("malicious.efi"), b"MZ-NOT-ALLOWED").unwrap();

        let res = efi::install_theme_directly(
            &fake_efi,
            "test-disk",
            Some(&src_theme),
            r"Custom\TestTheme",
            false,
            [0x00, 0x00, 0x00, 0x00],
        )
        .expect("install failed");

        assert_eq!(res.copied_icns, 1);
        let installed_dir = oc.join("Resources/Image/Custom/TestTheme");
        assert!(installed_dir.join("Background.icns").is_file());
        assert!(!installed_dir.join("malicious.efi").exists());

        // Verify restore brings back GoldenGate
        efi::restore_backup_directly(&fake_efi, "test-disk", Path::new(&res.backup.plist_path))
            .expect("restore failed");
        let restored = fs::read(oc.join("config.plist")).unwrap();
        let st = plist_ops::read_config_theme_state(&restored).unwrap();
        assert_eq!(st.picker_variant, r"Acidanthera\GoldenGate");
    }

    #[test]
    fn test_validate_theme_name_blocks_traversal_and_reserved() {
        assert!(themes::validate_theme_name("../evil").is_err());
        assert!(themes::validate_theme_name("GoldenGate").is_err());
        assert!(themes::validate_theme_name("TachibanaSherry").is_err());
        assert_eq!(themes::validate_theme_name("My Cool Theme").unwrap(), "My_Cool_Theme");
    }
}
