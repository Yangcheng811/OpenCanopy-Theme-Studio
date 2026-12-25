use crate::plist_ops::{self, BackupEntry, ConfigThemeState};
use crate::themes;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EfiError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Plist error: {0}")]
    Plist(#[from] plist_ops::PlistOpsError),
    #[error("Command failed: {0}")]
    Command(String),
    #[error("Invalid EFI path: {0}")]
    InvalidEfi(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EfiTarget {
    pub id: String,
    pub device: String,
    pub volume_name: String,
    pub size_display: String,
    pub mount_point: Option<String>,
    pub is_custom_folder: bool,
    pub is_internal: bool,
    pub has_opencore: bool,
    pub active_variant: Option<String>,
    pub config_state: Option<ConfigThemeState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallResult {
    pub target_id: String,
    pub picker_variant: String,
    pub copied_icns: usize,
    pub backup: BackupEntry,
    pub mount_point: String,
}

/// Inspect a mounted EFI root directory (either a mounted ESP or user-picked folder containing `EFI/OC/config.plist` or `OC/config.plist`).
pub fn resolve_oc_dir(efi_root: &Path) -> Option<PathBuf> {
    let p1 = efi_root.join("EFI").join("OC");
    if p1.join("config.plist").is_file() {
        return Some(p1);
    }
    let p2 = efi_root.join("OC");
    if p2.join("config.plist").is_file() {
        return Some(p2);
    }
    if efi_root.join("config.plist").is_file() {
        return Some(efi_root.to_path_buf());
    }
    None
}

pub fn inspect_custom_efi_folder(path: &Path) -> Result<EfiTarget, EfiError> {
    let Some(oc_dir) = resolve_oc_dir(path) else {
        return Err(EfiError::InvalidEfi(
            "Selected folder does not contain EFI/OC/config.plist or OC/config.plist.".into(),
        ));
    };
    let cfg_bytes = fs::read(oc_dir.join("config.plist"))?;
    let state = plist_ops::read_config_theme_state(&cfg_bytes)?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("EFI Folder")
        .to_string();
    Ok(EfiTarget {
        id: format!("folder:{}", path.to_string_lossy()),
        device: "Folder".into(),
        volume_name: name,
        size_display: "Local Folder".into(),
        mount_point: Some(path.to_string_lossy().to_string()),
        is_custom_folder: true,
        is_internal: false,
        has_opencore: true,
        active_variant: Some(state.picker_variant.clone()),
        config_state: Some(state),
    })
}

fn copy_safe_theme_files(src_dir: &Path, dst_dir: &Path) -> Result<usize, EfiError> {
    fs::create_dir_all(dst_dir)?;
    let mut copied_icns = 0usize;
    for entry in fs::read_dir(src_dir)?.flatten() {
        let p = entry.path();
        if themes::is_safe_theme_file(&p) {
            let fname = entry.file_name();
            fs::copy(&p, dst_dir.join(&fname))?;
            if fname.to_string_lossy().to_lowercase().ends_with(".icns") {
                copied_icns += 1;
            }
        }
    }
    Ok(copied_icns)
}

/// Direct (unprivileged) install onto a writable mounted EFI root or local EFI folder.
pub fn install_theme_directly(
    efi_root: &Path,
    device_label: &str,
    theme_source_dir: Option<&Path>,
    picker_variant: &str,
    enable_flavour_icons: bool,
    bg_bgr0: [u8; 4],
) -> Result<InstallResult, EfiError> {
    let oc_dir = resolve_oc_dir(efi_root)
        .ok_or_else(|| EfiError::InvalidEfi("EFI/OC/config.plist not found.".into()))?;
    let cfg_path = oc_dir.join("config.plist");
    let old_bytes = fs::read(&cfg_path)?;

    // 1. Always backup config.plist first
    let backup = plist_ops::create_backup(&old_bytes, device_label)?;

    // 2. Copy safe theme files if a custom theme folder is supplied
    let mut copied_icns = 0usize;
    if let Some(src_dir) = theme_source_dir {
        if let Some(sub) = picker_variant.strip_prefix(r"Custom\") {
            let dst = oc_dir
                .join("Resources")
                .join("Image")
                .join("Custom")
                .join(sub);
            copied_icns = copy_safe_theme_files(src_dir, &dst)?;
        }
    }

    // 3. Patch & atomically replace config.plist
    let new_bytes = plist_ops::patch_config_plist_bytes(
        &old_bytes,
        picker_variant,
        enable_flavour_icons,
        bg_bgr0,
    )?;
    let tmp = oc_dir.join("config.plist.octs-tmp");
    fs::write(&tmp, &new_bytes)?;
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("/usr/bin/plutil")
            .args(["-lint", &tmp.to_string_lossy()])
            .output()?;
        if !out.status.success() {
            let _ = fs::remove_file(&tmp);
            return Err(EfiError::Command(format!(
                "plutil -lint failed: {}",
                String::from_utf8_lossy(&out.stderr)
            )));
        }
    }
    #[cfg(target_os = "windows")]
    if let Ok(meta) = fs::metadata(&cfg_path) {
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            let _ = fs::set_permissions(&cfg_path, perms);
        }
    }
    fs::rename(&tmp, &cfg_path)?;

    Ok(InstallResult {
        target_id: device_label.to_string(),
        picker_variant: picker_variant.to_string(),
        copied_icns,
        backup,
        mount_point: efi_root.to_string_lossy().to_string(),
    })
}

pub fn restore_backup_directly(
    efi_root: &Path,
    device_label: &str,
    backup_plist_path: &Path,
) -> Result<BackupEntry, EfiError> {
    let oc_dir = resolve_oc_dir(efi_root)
        .ok_or_else(|| EfiError::InvalidEfi("EFI/OC/config.plist not found.".into()))?;
    let cfg_path = oc_dir.join("config.plist");
    let current_bytes = fs::read(&cfg_path)?;
    let restore_bytes = fs::read(backup_plist_path)?;
    // Validate backup plist before restoring
    let _ = plist_ops::read_config_theme_state(&restore_bytes)?;

    // Save pre-restore safety snapshot
    let safety = plist_ops::create_backup(&current_bytes, &format!("{}-pre-restore", device_label))?;

    let tmp = oc_dir.join("config.plist.octs-restore");
    fs::write(&tmp, &restore_bytes)?;
    #[cfg(target_os = "windows")]
    if let Ok(meta) = fs::metadata(&cfg_path) {
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            let _ = fs::set_permissions(&cfg_path, perms);
        }
    }
    fs::rename(&tmp, &cfg_path)?;
    Ok(safety)
}

// =============================================================================
// macOS Implementation (diskutil + osascript administrator authorization)
// =============================================================================
#[cfg(target_os = "macos")]
pub mod platform {
    use super::*;
    use plist::Value;
    use std::io::Cursor;
    use std::process::Command;

    fn run_cmd(bin: &str, args: &[&str]) -> Result<Vec<u8>, EfiError> {
        let out = Command::new(bin).args(args).output()?;
        if !out.status.success() {
            let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            return Err(EfiError::Command(if msg.is_empty() { stdout } else { msg }));
        }
        Ok(out.stdout)
    }

    fn run_as_admin(shell_cmd: &str) -> Result<String, EfiError> {
        let escaped = shell_cmd.replace('\\', "\\\\").replace('"', "\\\"");
        let script = format!("do shell script \"{}\" with administrator privileges", escaped);
        let out = run_cmd("/usr/bin/osascript", &["-e", &script])?;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    }

    fn format_bytes(bytes: u64) -> String {
        if bytes >= 1_000_000_000 {
            format!("{:.1} GB", bytes as f64 / 1_000_000_000.0)
        } else {
            format!("{:.0} MB", bytes as f64 / 1_000_000.0)
        }
    }

    pub fn list_efi_partitions() -> Vec<EfiTarget> {
        let Ok(list_bytes) = run_cmd("/usr/sbin/diskutil", &["list", "-plist"]) else {
            return Vec::new();
        };
        let Ok(val) = Value::from_reader(Cursor::new(list_bytes)) else {
            return Vec::new();
        };
        let Some(disks) = val
            .as_dictionary()
            .and_then(|d| d.get("AllDisksAndPartitions"))
            .and_then(|v| v.as_array())
        else {
            return Vec::new();
        };

        let mut targets = Vec::new();
        for disk in disks {
            let Some(parts) = disk
                .as_dictionary()
                .and_then(|d| d.get("Partitions"))
                .and_then(|v| v.as_array())
            else {
                continue;
            };
            for part in parts {
                let Some(pd) = part.as_dictionary() else { continue };
                let content = pd.get("Content").and_then(|v| v.as_string()).unwrap_or("");
                if content != "EFI" {
                    continue;
                }
                let Some(dev) = pd.get("DeviceIdentifier").and_then(|v| v.as_string()) else {
                    continue;
                };
                let size = pd.get("Size").and_then(|v| v.as_unsigned_integer()).unwrap_or(0);
                let vol_name = pd
                    .get("VolumeName")
                    .and_then(|v| v.as_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or("EFI")
                    .to_string();
                let mount_point = pd
                    .get("MountPoint")
                    .and_then(|v| v.as_string())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string());

                // Check internal flag via diskutil info -plist
                let is_internal = run_cmd("/usr/sbin/diskutil", &["info", "-plist", dev])
                    .ok()
                    .and_then(|b| Value::from_reader(Cursor::new(b)).ok())
                    .and_then(|v| v.as_dictionary().and_then(|d| d.get("Internal")).and_then(|b| b.as_boolean()))
                    .unwrap_or(true);

                let (has_opencore, active_variant, config_state) = if let Some(ref mp) = mount_point {
                    if let Some(oc_dir) = resolve_oc_dir(Path::new(mp)) {
                        if let Ok(bytes) = fs::read(oc_dir.join("config.plist")) {
                            if let Ok(st) = plist_ops::read_config_theme_state(&bytes) {
                                (true, Some(st.picker_variant.clone()), Some(st))
                            } else {
                                (true, None, None)
                            }
                        } else {
                            (false, None, None)
                        }
                    } else {
                        (false, None, None)
                    }
                } else {
                    (false, None, None)
                };

                targets.push(EfiTarget {
                    id: dev.to_string(),
                    device: dev.to_string(),
                    volume_name: vol_name,
                    size_display: format_bytes(size),
                    mount_point,
                    is_custom_folder: false,
                    is_internal,
                    has_opencore,
                    active_variant,
                    config_state,
                });
            }
        }
        targets
    }

    fn get_mount_point(device: &str) -> Option<String> {
        let bytes = run_cmd("/usr/sbin/diskutil", &["info", "-plist", device]).ok()?;
        let val = Value::from_reader(Cursor::new(bytes)).ok()?;
        val.as_dictionary()?
            .get("MountPoint")?
            .as_string()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
    }

    pub fn mount_efi(device: &str) -> Result<String, EfiError> {
        if let Some(mp) = get_mount_point(device) {
            return Ok(mp);
        }
        if run_cmd("/usr/sbin/diskutil", &["mount", device]).is_err() {
            let cmd = format!("/usr/sbin/diskutil mount '{}'", device.replace('\'', ""));
            run_as_admin(&cmd)?;
        }
        get_mount_point(device)
            .ok_or_else(|| EfiError::Command(format!("Mounted {} but could not find mount point", device)))
    }

    pub fn unmount_efi(device: &str) -> Result<(), EfiError> {
        if run_cmd("/usr/sbin/diskutil", &["unmount", device]).is_err() {
            let cmd = format!("/usr/sbin/diskutil unmount '{}'", device.replace('\'', ""));
            run_as_admin(&cmd)?;
        }
        Ok(())
    }

    pub fn install_theme_to_target(
        target: &EfiTarget,
        theme_source_dir: Option<&Path>,
        picker_variant: &str,
        enable_flavour_icons: bool,
        bg_bgr0: [u8; 4],
    ) -> Result<InstallResult, EfiError> {
        let mount_path = if target.is_custom_folder {
            target
                .mount_point
                .clone()
                .ok_or_else(|| EfiError::InvalidEfi("Missing folder path".into()))?
        } else {
            mount_efi(&target.device)?
        };

        let root = PathBuf::from(&mount_path);
        match install_theme_directly(
            &root,
            &target.device,
            theme_source_dir,
            picker_variant,
            enable_flavour_icons,
            bg_bgr0,
        ) {
            Ok(res) => Ok(res),
            Err(EfiError::Io(e)) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                // Privileged atomic write fallback when ESP requires root write access
                let oc_dir = resolve_oc_dir(&root)
                    .ok_or_else(|| EfiError::InvalidEfi("EFI/OC/config.plist not found.".into()))?;
                let cfg_path = oc_dir.join("config.plist");
                let old_bytes = fs::read(&cfg_path)?;
                let backup = plist_ops::create_backup(&old_bytes, &target.device)?;
                let new_bytes = plist_ops::patch_config_plist_bytes(
                    &old_bytes,
                    picker_variant,
                    enable_flavour_icons,
                    bg_bgr0,
                )?;
                let stage_dir = std::env::temp_dir().join(format!(
                    "octs-stage-{}",
                    chrono::Local::now().timestamp_millis()
                ));
                fs::create_dir_all(&stage_dir)?;
                let staged_cfg = stage_dir.join("config.plist");
                fs::write(&staged_cfg, &new_bytes)?;
                run_cmd("/usr/bin/plutil", &["-lint", &staged_cfg.to_string_lossy()])?;

                let mut copied_icns = 0usize;
                let mut copy_cmd = String::new();
                if let Some(src_dir) = theme_source_dir {
                    if let Some(sub) = picker_variant.strip_prefix(r"Custom\") {
                        let staged_theme = stage_dir.join("theme_files");
                        copied_icns = copy_safe_theme_files(src_dir, &staged_theme)?;
                        let dst_theme = oc_dir.join("Resources/Image/Custom").join(sub);
                        copy_cmd = format!(
                            "mkdir -p '{}' && cp -f '{}'/* '{}' && ",
                            dst_theme.to_string_lossy().replace('\'', "'\\''"),
                            staged_theme.to_string_lossy().replace('\'', "'\\''"),
                            dst_theme.to_string_lossy().replace('\'', "'\\''"),
                        );
                    }
                }
                let shell = format!(
                    "set -e; {}cp -f '{}' '{}.new' && /usr/bin/plutil -lint '{}.new' >/dev/null && mv -f '{}.new' '{}'",
                    copy_cmd,
                    staged_cfg.to_string_lossy().replace('\'', "'\\''"),
                    cfg_path.to_string_lossy().replace('\'', "'\\''"),
                    cfg_path.to_string_lossy().replace('\'', "'\\''"),
                    cfg_path.to_string_lossy().replace('\'', "'\\''"),
                    cfg_path.to_string_lossy().replace('\'', "'\\''"),
                );
                let res = run_as_admin(&shell);
                let _ = fs::remove_dir_all(&stage_dir);
                res?;
                Ok(InstallResult {
                    target_id: target.id.clone(),
                    picker_variant: picker_variant.to_string(),
                    copied_icns,
                    backup,
                    mount_point: mount_path,
                })
            }
            Err(e) => Err(e),
        }
    }

    pub fn restore_backup_to_target(
        target: &EfiTarget,
        backup_plist_path: &Path,
    ) -> Result<BackupEntry, EfiError> {
        let mount_path = if target.is_custom_folder {
            target
                .mount_point
                .clone()
                .ok_or_else(|| EfiError::InvalidEfi("Missing folder path".into()))?
        } else {
            mount_efi(&target.device)?
        };
        let root = PathBuf::from(&mount_path);
        match restore_backup_directly(&root, &target.device, backup_plist_path) {
            Ok(b) => Ok(b),
            Err(EfiError::Io(e)) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                let oc_dir = resolve_oc_dir(&root)
                    .ok_or_else(|| EfiError::InvalidEfi("EFI/OC/config.plist not found.".into()))?;
                let cfg_path = oc_dir.join("config.plist");
                let current_bytes = fs::read(&cfg_path)?;
                let safety = plist_ops::create_backup(&current_bytes, &format!("{}-pre-restore", target.device))?;
                let shell = format!(
                    "set -e; /usr/bin/plutil -lint '{}' >/dev/null && cp -f '{}' '{}.new' && mv -f '{}.new' '{}'",
                    backup_plist_path.to_string_lossy().replace('\'', "'\\''"),
                    backup_plist_path.to_string_lossy().replace('\'', "'\\''"),
                    cfg_path.to_string_lossy().replace('\'', "'\\''"),
                    cfg_path.to_string_lossy().replace('\'', "'\\''"),
                    cfg_path.to_string_lossy().replace('\'', "'\\''"),
                );
                run_as_admin(&shell)?;
                Ok(safety)
            }
            Err(e) => Err(e),
        }
    }
}

// =============================================================================
// Windows Implementation (PowerShell GPT ESP discovery + UAC mount/install)
// =============================================================================
#[cfg(target_os = "windows")]
pub mod platform {
    use super::*;
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    fn run_ps(script: &str) -> Result<String, EfiError> {
        let out = Command::new("powershell.exe")
            .creation_flags(CREATE_NO_WINDOW)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                script,
            ])
            .output()?;
        if !out.status.success() {
            return Err(EfiError::Command(
                String::from_utf8_lossy(&out.stderr).trim().to_string(),
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    fn run_ps_elevated(ps_script_path: &Path) -> Result<(), EfiError> {
        let cmd = format!(
            "$p = Start-Process -FilePath 'powershell.exe' -Verb RunAs -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','{}'; $p.WaitForExit(); if ($p.ExitCode -ne 0) {{ exit $p.ExitCode }}",
            ps_script_path.to_string_lossy().replace('\'', "''")
        );
        let _ = run_ps(&cmd)?;
        Ok(())
    }

    fn read_efi_config_elevated(efi_root: &Path) -> Result<(PathBuf, Vec<u8>), EfiError> {
        let stage = std::env::temp_dir().join(format!(
            "octs-read-{}",
            chrono::Local::now().timestamp_millis()
        ));
        fs::create_dir_all(&stage)?;
        let out_cfg = stage.join("config.plist");
        let out_dir_txt = stage.join("oc_dir.txt");
        let root_esc = efi_root.to_string_lossy().replace('\'', "''");
        let out_cfg_esc = out_cfg.to_string_lossy().replace('\'', "''");
        let out_dir_esc = out_dir_txt.to_string_lossy().replace('\'', "''");
        let ps = format!(
            "$ErrorActionPreference = 'Stop'\n\
             $root = '{}'\n\
             $candidates = @((Join-Path $root 'EFI\\OC'), (Join-Path $root 'OC'), $root)\n\
             $found = $null\n\
             foreach ($c in $candidates) {{ if (Test-Path -LiteralPath (Join-Path $c 'config.plist') -PathType Leaf) {{ $found = $c; break }} }}\n\
             if (-not $found) {{ throw 'EFI\\OC\\config.plist not found.' }}\n\
             Set-Content -LiteralPath '{}' -Value $found -NoNewline -Encoding UTF8\n\
             Copy-Item -Force -LiteralPath (Join-Path $found 'config.plist') -Destination '{}'\n",
            root_esc, out_dir_esc, out_cfg_esc
        );
        let ps_file = stage.join("read.ps1");
        fs::write(&ps_file, ps)?;
        if let Err(e) = run_ps_elevated(&ps_file) {
            let _ = fs::remove_dir_all(&stage);
            return Err(e);
        }
        let oc_dir_str = fs::read_to_string(&out_dir_txt)
            .map(|s| s.trim_start_matches('\u{feff}').trim().to_string())?;
        let bytes = fs::read(&out_cfg)?;
        let _ = fs::remove_dir_all(&stage);
        Ok((PathBuf::from(oc_dir_str), bytes))
    }

    fn format_bytes(bytes: u64) -> String {
        if bytes >= 1_000_000_000 {
            format!("{:.1} GB", bytes as f64 / 1_000_000_000.0)
        } else {
            format!("{:.0} MB", bytes as f64 / 1_000_000.0)
        }
    }

    #[derive(Deserialize)]
    struct WinPartRow {
        #[serde(rename = "DiskNumber")]
        disk_number: u32,
        #[serde(rename = "PartitionNumber")]
        partition_number: u32,
        #[serde(rename = "DriveLetter")]
        drive_letter: Option<String>,
        #[serde(rename = "Size")]
        size: u64,
        #[serde(rename = "BusType")]
        bus_type: Option<String>,
    }

    pub fn list_efi_partitions() -> Vec<EfiTarget> {
        let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$parts = Get-Partition | Where-Object { $_.GptType -eq '{c12a7328-f81f-11d2-ba4b-00a0c93ec93b}' }
$res = foreach ($p in $parts) {
    $d = Get-Disk -Number $p.DiskNumber
    [PSCustomObject]@{
        DiskNumber = [uint32]$p.DiskNumber
        PartitionNumber = [uint32]$p.PartitionNumber
        DriveLetter = if ($p.DriveLetter) { [string]$p.DriveLetter } else { $null }
        Size = [uint64]$p.Size
        BusType = if ($d) { [string]$d.BusType } else { 'Unknown' }
    }
}
if ($res) { @($res) | ConvertTo-Json -Compress } else { '[]' }
"#;
        let Ok(json_str) = run_ps(script) else {
            return Vec::new();
        };
        let rows: Vec<WinPartRow> = serde_json::from_str(&json_str).unwrap_or_default();
        let mut targets = Vec::new();
        for r in rows {
            let dev = format!("Disk{}Part{}", r.disk_number, r.partition_number);
            let mount_point = r
                .drive_letter
                .as_deref()
                .filter(|s| !s.trim().is_empty() && *s != "\0")
                .map(|s| format!("{}:\\", s.trim()));
            let is_internal = !matches!(r.bus_type.as_deref(), Some("USB"));

            let (has_opencore, active_variant, config_state) = if let Some(ref mp) = mount_point {
                if let Some(oc_dir) = resolve_oc_dir(Path::new(mp)) {
                    if let Ok(bytes) = fs::read(oc_dir.join("config.plist")) {
                        if let Ok(st) = plist_ops::read_config_theme_state(&bytes) {
                            (true, Some(st.picker_variant.clone()), Some(st))
                        } else {
                            (true, None, None)
                        }
                    } else {
                        (false, None, None)
                    }
                } else {
                    (false, None, None)
                }
            } else {
                (false, None, None)
            };

            targets.push(EfiTarget {
                id: dev.clone(),
                device: dev,
                volume_name: format!("EFI (Disk {})", r.disk_number),
                size_display: format_bytes(r.size),
                mount_point,
                is_custom_folder: false,
                is_internal,
                has_opencore,
                active_variant,
                config_state,
            });
        }
        targets
    }

    fn parse_disk_part(device: &str) -> Option<(u32, u32)> {
        let rest = device.strip_prefix("Disk")?;
        let (d, p) = rest.split_once("Part")?;
        Some((d.parse().ok()?, p.parse().ok()?))
    }

    fn find_free_drive_letter() -> char {
        for c in ['S', 'Z', 'Y', 'X', 'W', 'V', 'T', 'R', 'Q'] {
            let p = format!("{}:\\", c);
            if !Path::new(&p).exists() {
                return c;
            }
        }
        'S'
    }

    pub fn mount_efi(device: &str) -> Result<String, EfiError> {
        let (disk, part) = parse_disk_part(device)
            .ok_or_else(|| EfiError::InvalidEfi(format!("Invalid Windows partition id: {}", device)))?;
        // Check if already mounted
        if let Some(t) = list_efi_partitions().into_iter().find(|t| t.device == device) {
            if let Some(mp) = t.mount_point {
                return Ok(mp);
            }
        }
        let letter = find_free_drive_letter();
        let ps = format!(
            "Add-PartitionAccessPath -DiskNumber {} -PartitionNumber {} -AccessPath '{}:' -ErrorAction Stop\n",
            disk, part, letter
        );
        if run_ps(&ps).is_err() {
            let script_path = std::env::temp_dir().join("octs-mount-efi.ps1");
            fs::write(&script_path, &ps)?;
            let res = run_ps_elevated(&script_path);
            let _ = fs::remove_file(&script_path);
            res?;
        }
        let mp = format!("{}:\\", letter);
        if Path::new(&mp).exists() {
            Ok(mp)
        } else {
            Err(EfiError::Command(format!(
                "Could not mount {} at {}. Please approve the UAC prompt.",
                device, mp
            )))
        }
    }

    pub fn unmount_efi(device: &str) -> Result<(), EfiError> {
        let (disk, part) = parse_disk_part(device)
            .ok_or_else(|| EfiError::InvalidEfi(format!("Invalid Windows partition id: {}", device)))?;
        let Some(t) = list_efi_partitions().into_iter().find(|t| t.device == device) else {
            return Ok(());
        };
        let Some(mp) = t.mount_point else { return Ok(()); };
        let letter = mp.chars().next().unwrap_or('S');
        let ps = format!(
            "Remove-PartitionAccessPath -DiskNumber {} -PartitionNumber {} -AccessPath '{}:' -ErrorAction Stop\n",
            disk, part, letter
        );
        if run_ps(&ps).is_err() {
            let script_path = std::env::temp_dir().join("octs-unmount-efi.ps1");
            fs::write(&script_path, &ps)?;
            let res = run_ps_elevated(&script_path);
            let _ = fs::remove_file(&script_path);
            res?;
        }
        Ok(())
    }

    pub fn install_theme_to_target(
        target: &EfiTarget,
        theme_source_dir: Option<&Path>,
        picker_variant: &str,
        enable_flavour_icons: bool,
        bg_bgr0: [u8; 4],
    ) -> Result<InstallResult, EfiError> {
        let mount_path = if target.is_custom_folder {
            target
                .mount_point
                .clone()
                .ok_or_else(|| EfiError::InvalidEfi("Missing folder path".into()))?
        } else {
            mount_efi(&target.device)?
        };
        let root = PathBuf::from(&mount_path);
        match install_theme_directly(
            &root,
            &target.device,
            theme_source_dir,
            picker_variant,
            enable_flavour_icons,
            bg_bgr0,
        ) {
            Ok(res) => Ok(res),
            Err(EfiError::Io(e)) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                // Stage files in user temp dir and apply with UAC elevation
                let (oc_dir, old_bytes) = match resolve_oc_dir(&root)
                    .and_then(|d| fs::read(d.join("config.plist")).ok().map(|b| (d, b)))
                {
                    Some(pair) => pair,
                    None => read_efi_config_elevated(&root)?,
                };
                let cfg_path = oc_dir.join("config.plist");
                let backup = plist_ops::create_backup(&old_bytes, &target.device)?;
                let new_bytes = plist_ops::patch_config_plist_bytes(
                    &old_bytes,
                    picker_variant,
                    enable_flavour_icons,
                    bg_bgr0,
                )?;
                let stage_dir = std::env::temp_dir().join(format!(
                    "octs-stage-{}",
                    chrono::Local::now().timestamp_millis()
                ));
                fs::create_dir_all(&stage_dir)?;
                let staged_cfg = stage_dir.join("config.plist");
                fs::write(&staged_cfg, &new_bytes)?;

                let mut copied_icns = 0usize;
                let mut ps_body = String::from("$ErrorActionPreference = 'Stop'\n");
                if let Some(src_dir) = theme_source_dir {
                    if let Some(sub) = picker_variant.strip_prefix(r"Custom\") {
                        let staged_theme = stage_dir.join("theme_files");
                        copied_icns = copy_safe_theme_files(src_dir, &staged_theme)?;
                        let dst_theme = oc_dir.join("Resources\\Image\\Custom").join(sub);
                        ps_body.push_str(&format!(
                            "New-Item -ItemType Directory -Force -Path '{}' | Out-Null\nCopy-Item -Force -Path '{}\\*' -Destination '{}'\n",
                            dst_theme.to_string_lossy().replace('\'', "''"),
                            staged_theme.to_string_lossy().replace('\'', "''"),
                            dst_theme.to_string_lossy().replace('\'', "''"),
                        ));
                    }
                }
                ps_body.push_str(&format!(
                    "Copy-Item -Force -Path '{}' -Destination '{}'\n",
                    staged_cfg.to_string_lossy().replace('\'', "''"),
                    cfg_path.to_string_lossy().replace('\'', "''"),
                ));
                let ps_file = stage_dir.join("apply.ps1");
                fs::write(&ps_file, ps_body)?;
                let res = run_ps_elevated(&ps_file);
                let _ = fs::remove_dir_all(&stage_dir);
                res?;
                Ok(InstallResult {
                    target_id: target.id.clone(),
                    picker_variant: picker_variant.to_string(),
                    copied_icns,
                    backup,
                    mount_point: mount_path,
                })
            }
            Err(e) => Err(e),
        }
    }

    pub fn restore_backup_to_target(
        target: &EfiTarget,
        backup_plist_path: &Path,
    ) -> Result<BackupEntry, EfiError> {
        let mount_path = if target.is_custom_folder {
            target
                .mount_point
                .clone()
                .ok_or_else(|| EfiError::InvalidEfi("Missing folder path".into()))?
        } else {
            mount_efi(&target.device)?
        };
        let root = PathBuf::from(&mount_path);
        match restore_backup_directly(&root, &target.device, backup_plist_path) {
            Ok(b) => Ok(b),
            Err(EfiError::Io(e)) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                let (oc_dir, current_bytes) = match resolve_oc_dir(&root)
                    .and_then(|d| fs::read(d.join("config.plist")).ok().map(|b| (d, b)))
                {
                    Some(pair) => pair,
                    None => read_efi_config_elevated(&root)?,
                };
                let cfg_path = oc_dir.join("config.plist");
                let safety = plist_ops::create_backup(&current_bytes, &format!("{}-pre-restore", target.device))?;
                let ps_file = std::env::temp_dir().join("octs-restore.ps1");
                let ps = format!(
                    "Copy-Item -Force -Path '{}' -Destination '{}' -ErrorAction Stop\n",
                    backup_plist_path.to_string_lossy().replace('\'', "''"),
                    cfg_path.to_string_lossy().replace('\'', "''"),
                );
                fs::write(&ps_file, ps)?;
                let res = run_ps_elevated(&ps_file);
                let _ = fs::remove_file(&ps_file);
                res?;
                Ok(safety)
            }
            Err(e) => Err(e),
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub mod platform {
    use super::*;
    pub fn list_efi_partitions() -> Vec<EfiTarget> { Vec::new() }
    pub fn mount_efi(_device: &str) -> Result<String, EfiError> {
        Err(EfiError::Command("Use Pick EFI Folder on this OS.".into()))
    }
    pub fn unmount_efi(_device: &str) -> Result<(), EfiError> { Ok(()) }
    pub fn install_theme_to_target(
        target: &EfiTarget,
        theme_source_dir: Option<&Path>,
        picker_variant: &str,
        enable_flavour_icons: bool,
        bg_bgr0: [u8; 4],
    ) -> Result<InstallResult, EfiError> {
        let mp = target.mount_point.as_ref().ok_or_else(|| EfiError::InvalidEfi("Missing mount point".into()))?;
        install_theme_directly(Path::new(mp), &target.device, theme_source_dir, picker_variant, enable_flavour_icons, bg_bgr0)
    }
    pub fn restore_backup_to_target(target: &EfiTarget, backup_plist_path: &Path) -> Result<BackupEntry, EfiError> {
        let mp = target.mount_point.as_ref().ok_or_else(|| EfiError::InvalidEfi("Missing mount point".into()))?;
        restore_backup_directly(Path::new(mp), &target.device, backup_plist_path)
    }
}
