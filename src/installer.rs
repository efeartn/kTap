//! Cross-platform installation, shortcut management, and safe uninstallation for kTap.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
#[cfg(target_os = "windows")]
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use serde_json::json;

use crate::config::{get_config_dir, home_dir, is_test_binary_env};
use crate::VERSION;

pub const UNINSTALL_REG_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\kTap";
pub const EMBEDDED_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

#[derive(Debug, Clone)]
pub struct InstallManifest {
    pub version: String,
    pub installed_exe: PathBuf,
    pub desktop_shortcut: Option<PathBuf>,
    pub start_menu_shortcut: Option<PathBuf>,
    pub config_dir: PathBuf,
}

#[derive(Debug, Clone)]
pub struct UninstallResult {
    pub uninstalled_dir: PathBuf,
    pub purged_user_data: bool,
}

struct HostProtectedPaths {
    install_dirs: HashSet<PathBuf>,
    shortcuts: HashSet<PathBuf>,
}

fn canonical_or_norm(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

fn protected_host_paths() -> &'static HostProtectedPaths {
    static PROTECTED: OnceLock<HostProtectedPaths> = OnceLock::new();
    PROTECTED.get_or_init(|| {
        let home = home_dir();
        let desktop_base = std::env::var("USERPROFILE")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.clone())
            .join("Desktop");

        let start_base = std::env::var("APPDATA")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Roaming"))
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs");

        let local_programs = std::env::var("LOCALAPPDATA")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Local"))
            .join("Programs");

        let xdg_apps = std::env::var("XDG_DATA_HOME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local").join("share"))
            .join("applications");

        let mut install_dirs = HashSet::new();
        for brand in ["kTap", "KeyForge"] {
            let dir = if cfg!(target_os = "windows") {
                local_programs.join(brand)
            } else if cfg!(target_os = "macos") {
                home.join("Applications").join(brand)
            } else {
                home.join(".local").join("share").join(brand)
            };
            install_dirs.insert(canonical_or_norm(&dir));
        }

        let mut shortcuts = HashSet::new();
        for p in [
            desktop_base.join("kTap.lnk"),
            desktop_base.join("KeyForge.lnk"),
            start_base.join("kTap.lnk"),
            start_base.join("KeyForge.lnk"),
            home.join("Desktop").join("kTap"),
            home.join("Desktop").join("KeyForge"),
            home.join("Desktop").join("kTap.desktop"),
            home.join("Desktop").join("KeyForge.desktop"),
            xdg_apps.join("ktap.desktop"),
            xdg_apps.join("keyforge.desktop"),
        ] {
            shortcuts.insert(canonical_or_norm(&p));
        }
        HostProtectedPaths {
            install_dirs,
            shortcuts,
        }
    })
}

pub fn init_host_protection_snapshot() {
    let _ = protected_host_paths();
}

pub fn is_protected_host_shortcut(path: &Path) -> bool {
    if !is_test_binary_env() {
        return false;
    }
    protected_host_paths()
        .shortcuts
        .contains(&canonical_or_norm(path))
}

pub fn is_protected_host_install_dir(path: &Path) -> bool {
    if !is_test_binary_env() {
        return false;
    }
    protected_host_paths()
        .install_dirs
        .contains(&canonical_or_norm(path))
}

/// Return the default per-user installation directory for kTap.
pub fn get_default_install_dir() -> PathBuf {
    for env_key in ["KTAP_INSTALL_DIR", "KEYFORGE_INSTALL_DIR"] {
        if let Ok(env_dir) = std::env::var(env_key) {
            let trimmed = env_dir.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed);
            }
        }
    }

    if cfg!(target_os = "windows") {
        let base = std::env::var("LOCALAPPDATA")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join("AppData").join("Local"));
        return base.join("Programs").join("kTap");
    }

    if cfg!(target_os = "macos") {
        return home_dir().join("Applications").join("kTap");
    }

    home_dir().join(".local").join("share").join("kTap")
}

/// Return `true` if launched from a standalone `*Setup*` installer executable.
pub fn is_running_as_setup_installer(argv0: Option<&str>) -> bool {
    let candidate = argv0
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok());
    candidate
        .and_then(|p| {
            p.file_stem()
                .map(|s| s.to_string_lossy().to_ascii_lowercase())
        })
        .is_some_and(|stem| stem.contains("setup"))
}

#[cfg(windows)]
fn resolve_windows_desktop_dir() -> Option<PathBuf> {
    use windows_sys::core::GUID;
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::SHGetKnownFolderPath;

    const FOLDERID_DESKTOP_GUID: GUID = GUID {
        data1: 0xB4BF_CC3A,
        data2: 0xDB2C,
        data3: 0x424C,
        data4: [0xB0, 0x29, 0x7F, 0xE9, 0x9A, 0x87, 0xC6, 0x41],
    };

    let mut raw: *mut u16 = std::ptr::null_mut();
    let hr =
        unsafe { SHGetKnownFolderPath(&FOLDERID_DESKTOP_GUID, 0, std::ptr::null_mut(), &mut raw) };
    if hr < 0 || raw.is_null() {
        return None;
    }
    let mut len = 0usize;
    unsafe {
        while *raw.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(raw, len);
        let path_str = String::from_utf16_lossy(slice);
        CoTaskMemFree(raw as *const std::ffi::c_void);
        if path_str.trim().is_empty() {
            None
        } else {
            Some(PathBuf::from(path_str))
        }
    }
}

pub fn get_windows_shortcut_paths() -> (PathBuf, PathBuf) {
    #[cfg(windows)]
    let desktop_dir = resolve_windows_desktop_dir().unwrap_or_else(|| {
        std::env::var("USERPROFILE")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(home_dir)
            .join("Desktop")
    });
    #[cfg(not(windows))]
    let desktop_dir = std::env::var("USERPROFILE")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(home_dir)
        .join("Desktop");

    let desktop = desktop_dir.join("kTap.lnk");

    let roaming = std::env::var("APPDATA")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join("AppData").join("Roaming"));
    let start_menu = roaming
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("kTap.lnk");
    (desktop, start_menu)
}

fn get_linux_shortcut_paths() -> (PathBuf, PathBuf) {
    let desktop = home_dir().join("Desktop").join("kTap.desktop");
    let data_base = std::env::var("XDG_DATA_HOME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local").join("share"));
    let app_menu = data_base.join("applications").join("ktap.desktop");
    (desktop, app_menu)
}

fn get_macos_shortcut_path() -> PathBuf {
    home_dir().join("Desktop").join("kTap")
}

#[cfg(windows)]
pub fn create_windows_shortcut(shortcut_path: &Path, target_exe: &Path, description: &str) -> bool {
    use std::ffi::c_void;
    use windows_sys::core::GUID;
    use windows_sys::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };

    if is_protected_host_shortcut(shortcut_path) {
        return false;
    }
    if let Some(parent) = shortcut_path.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            return false;
        }
    }

    const CLSID_SHELL_LINK: GUID = GUID {
        data1: 0x0002_1401,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };
    const IID_ISHELL_LINK_W: GUID = GUID {
        data1: 0x0002_14F9,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };
    const IID_IPERSIST_FILE: GUID = GUID {
        data1: 0x0000_010B,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };

    #[repr(C)]
    struct ComRaw {
        vtbl: *const *const c_void,
    }

    unsafe {
        let init_hr = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        // S_OK (0) or S_FALSE (1) require matching CoUninitialize; RPC_E_CHANGED_MODE (0x80010106) means already initialized with another model.
        let need_uninit = init_hr == 0 || init_hr == 1;

        let mut shell_link_ptr: *mut c_void = std::ptr::null_mut();
        let hr = CoCreateInstance(
            &CLSID_SHELL_LINK,
            std::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_ISHELL_LINK_W,
            &mut shell_link_ptr,
        );
        if hr < 0 || shell_link_ptr.is_null() {
            if need_uninit {
                CoUninitialize();
            }
            return false;
        }

        let sl = shell_link_ptr as *mut ComRaw;
        let sl_vtbl = (*sl).vtbl;
        let qi: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32 =
            std::mem::transmute(*sl_vtbl.add(0));
        let release_sl: unsafe extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(*sl_vtbl.add(2));
        let set_description: unsafe extern "system" fn(*mut c_void, *const u16) -> i32 =
            std::mem::transmute(*sl_vtbl.add(7));
        let set_working_dir: unsafe extern "system" fn(*mut c_void, *const u16) -> i32 =
            std::mem::transmute(*sl_vtbl.add(9));
        let set_icon_location: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> i32 =
            std::mem::transmute(*sl_vtbl.add(17));
        let set_path: unsafe extern "system" fn(*mut c_void, *const u16) -> i32 =
            std::mem::transmute(*sl_vtbl.add(20));

        let target_str = target_exe.to_string_lossy();
        let work_dir_str = target_exe
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let target_w = to_wide_null(&target_str);
        let work_w = to_wide_null(&work_dir_str);
        let desc_w = to_wide_null(description);
        let lnk_w = to_wide_null(&shortcut_path.to_string_lossy());

        let mut ok = set_path(shell_link_ptr, target_w.as_ptr()) >= 0
            && set_working_dir(shell_link_ptr, work_w.as_ptr()) >= 0
            && set_description(shell_link_ptr, desc_w.as_ptr()) >= 0
            && set_icon_location(shell_link_ptr, target_w.as_ptr(), 0) >= 0;

        let mut persist_ptr: *mut c_void = std::ptr::null_mut();
        if ok
            && qi(shell_link_ptr, &IID_IPERSIST_FILE, &mut persist_ptr) >= 0
            && !persist_ptr.is_null()
        {
            let pf = persist_ptr as *mut ComRaw;
            let pf_vtbl = (*pf).vtbl;
            let release_pf: unsafe extern "system" fn(*mut c_void) -> u32 =
                std::mem::transmute(*pf_vtbl.add(2));
            let save_pf: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> i32 =
                std::mem::transmute(*pf_vtbl.add(6));
            ok = save_pf(persist_ptr, lnk_w.as_ptr(), 1) >= 0;
            release_pf(persist_ptr);
        } else {
            ok = false;
        }

        release_sl(shell_link_ptr);
        if need_uninit {
            CoUninitialize();
        }
        ok && shortcut_path.exists()
    }
}

#[cfg(not(windows))]
pub fn create_windows_shortcut(
    _shortcut_path: &Path,
    _target_exe: &Path,
    _description: &str,
) -> bool {
    false
}

#[cfg(target_os = "windows")]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(target_os = "windows")]
fn read_windows_uninstall_reg_sz(name: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, REG_SZ,
    };

    let subkey = to_wide_null(UNINSTALL_REG_SUBKEY);
    let val_name = to_wide_null(name);
    let mut hkey: HKEY = std::ptr::null_mut();
    let rc = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if rc != 0 || hkey.is_null() {
        return None;
    }

    let mut reg_type: u32 = 0;
    let mut byte_len: u32 = 0;
    let probe = unsafe {
        RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            std::ptr::null(),
            &mut reg_type,
            std::ptr::null_mut(),
            &mut byte_len,
        )
    };
    if probe != 0 || reg_type != REG_SZ || byte_len == 0 || byte_len > 65_536 {
        unsafe {
            RegCloseKey(hkey);
        }
        return None;
    }

    let word_len = (byte_len as usize).div_ceil(2);
    let mut buf = vec![0u16; word_len];
    let rc = unsafe {
        RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            std::ptr::null(),
            &mut reg_type,
            buf.as_mut_ptr() as *mut u8,
            &mut byte_len,
        )
    };
    unsafe {
        RegCloseKey(hkey);
    }
    if rc != 0 || reg_type != REG_SZ {
        return None;
    }
    let valid_words = (byte_len as usize) / 2;
    let slice = &buf[..valid_words.min(buf.len())];
    let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
    Some(String::from_utf16_lossy(&slice[..end]))
}

#[cfg(target_os = "windows")]
fn windows_uninstall_has_value(name: &str) -> bool {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };

    let subkey = to_wide_null(UNINSTALL_REG_SUBKEY);
    let val_name = to_wide_null(name);
    let mut hkey: HKEY = std::ptr::null_mut();
    let rc = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if rc != 0 || hkey.is_null() {
        return false;
    }
    let mut reg_type: u32 = 0;
    let mut byte_len: u32 = 0;
    let probe = unsafe {
        RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            std::ptr::null(),
            &mut reg_type,
            std::ptr::null_mut(),
            &mut byte_len,
        )
    };
    unsafe {
        RegCloseKey(hkey);
    }
    probe == 0
}

fn register_windows_uninstaller(target_dir: &Path, installed_exe: &Path) -> bool {
    if is_test_binary_env() {
        return false;
    }
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::System::Registry::{
            RegCloseKey, RegCreateKeyW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, REG_DWORD, REG_SZ,
        };
        let subkey = to_wide_null(UNINSTALL_REG_SUBKEY);
        let mut hkey: HKEY = std::ptr::null_mut();
        let rc = unsafe { RegCreateKeyW(HKEY_CURRENT_USER, subkey.as_ptr(), &mut hkey) };
        if rc != 0 {
            return false;
        }
        let set_sz = |name: &str, val: &str| {
            let n = to_wide_null(name);
            let v = to_wide_null(val);
            unsafe {
                RegSetValueExW(
                    hkey,
                    n.as_ptr(),
                    0,
                    REG_SZ,
                    v.as_ptr() as *const u8,
                    (v.len() * 2) as u32,
                );
            }
        };
        let set_dword = |name: &str, val: u32| {
            let n = to_wide_null(name);
            let bytes = val.to_le_bytes();
            unsafe {
                RegSetValueExW(
                    hkey,
                    n.as_ptr(),
                    0,
                    REG_DWORD,
                    bytes.as_ptr(),
                    bytes.len() as u32,
                );
            }
        };

        let exe_s = installed_exe.to_string_lossy();
        let dir_s = target_dir.to_string_lossy();
        let install_date = chrono::Local::now().format("%Y%m%d").to_string();
        set_sz("DisplayName", "kTap");
        set_sz("DisplayVersion", VERSION);
        set_sz("Publisher", "kTap Open Source");
        set_sz("URLInfoAbout", "https://github.com/efeartn/kTap");
        set_sz("HelpLink", "https://github.com/efeartn/kTap/issues");
        set_sz("DisplayIcon", &exe_s);
        set_sz("InstallLocation", &dir_s);
        set_sz("InstallDate", &install_date);
        set_sz("UninstallString", &format!("\"{exe_s}\" --uninstall"));
        set_sz(
            "QuietUninstallString",
            &format!("\"{exe_s}\" --uninstall --silent"),
        );
        if let Ok(meta) = std::fs::metadata(installed_exe) {
            let kib = meta.len().div_ceil(1024).max(1) as u32;
            set_dword("EstimatedSize", kib);
        }
        set_dword("NoModify", 1);
        set_dword("NoRepair", 1);
        unsafe {
            RegCloseKey(hkey);
        }
        true
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (target_dir, installed_exe);
        false
    }
}

/// Refresh `install_manifest.json` and Windows Uninstall registry metadata for an installed binary.
/// Returns `true` if either the manifest or registry entry was updated.
pub fn sync_installed_metadata(installed_exe: &Path) -> bool {
    let Some(target_dir) = installed_exe.parent() else {
        return false;
    };
    if is_protected_host_install_dir(target_dir) {
        return false;
    }

    let manifest_path = target_dir.join("install_manifest.json");
    let has_manifest = manifest_path.is_file();

    #[cfg(target_os = "windows")]
    let matches_windows_install = if !is_test_binary_env() {
        let target_norm = canonical_or_norm(target_dir)
            .to_string_lossy()
            .to_ascii_lowercase();
        let reg_loc_matches = read_windows_uninstall_reg_sz("InstallLocation").is_some_and(|loc| {
            canonical_or_norm(Path::new(&loc))
                .to_string_lossy()
                .to_ascii_lowercase()
                == target_norm
        });
        let default_norm = canonical_or_norm(&get_default_install_dir())
            .to_string_lossy()
            .to_ascii_lowercase();
        reg_loc_matches
            || (target_norm == default_norm
                && read_windows_uninstall_reg_sz("DisplayVersion").is_some())
    } else {
        false
    };
    #[cfg(not(target_os = "windows"))]
    let matches_windows_install = false;

    if !has_manifest && !matches_windows_install {
        return false;
    }

    let exe_s = installed_exe.to_string_lossy().to_string();
    let mut updated = false;

    if has_manifest {
        if let Ok(raw) = std::fs::read_to_string(&manifest_path) {
            if let Ok(serde_json::Value::Object(mut map)) = serde_json::from_str(&raw) {
                let ver_ok = map.get("version").and_then(|v| v.as_str()) == Some(VERSION);
                let exe_ok = map.get("installed_exe").and_then(|v| v.as_str()) == Some(&exe_s);
                if !ver_ok || !exe_ok {
                    map.insert("version".to_string(), json!(VERSION));
                    map.insert("installed_exe".to_string(), json!(exe_s));
                    if let Ok(mut text) =
                        serde_json::to_string_pretty(&serde_json::Value::Object(map))
                    {
                        text.push('\n');
                        if std::fs::write(&manifest_path, text).is_ok() {
                            updated = true;
                        }
                    }
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    if !is_test_binary_env() {
        let ver_stale = read_windows_uninstall_reg_sz("DisplayVersion").as_deref() != Some(VERSION);
        let icon_stale = read_windows_uninstall_reg_sz("DisplayIcon").as_deref() != Some(&exe_s);
        let size_missing = !windows_uninstall_has_value("EstimatedSize");
        if (ver_stale || icon_stale || size_missing)
            && register_windows_uninstaller(target_dir, installed_exe)
        {
            updated = true;
        }
    }

    updated
}

#[cfg(target_os = "windows")]
fn unregister_windows_uninstaller() {
    if is_test_binary_env() {
        return;
    }
    use windows_sys::Win32::System::Registry::{RegDeleteKeyW, HKEY_CURRENT_USER};
    let subkey = to_wide_null(UNINSTALL_REG_SUBKEY);
    unsafe {
        let _ = RegDeleteKeyW(HKEY_CURRENT_USER, subkey.as_ptr());
    }
}

#[cfg(not(target_os = "windows"))]
fn unregister_windows_uninstaller() {}

#[cfg(unix)]
fn create_macos_shortcut(shortcut_path: &Path, target_exe: &Path) -> bool {
    if is_protected_host_shortcut(shortcut_path) {
        return false;
    }
    if let Some(parent) = shortcut_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if shortcut_path.exists() || shortcut_path.is_symlink() {
        let _ = std::fs::remove_file(shortcut_path);
    }
    std::os::unix::fs::symlink(target_exe, shortcut_path).is_ok()
}

#[cfg(not(unix))]
fn create_macos_shortcut(_shortcut_path: &Path, _target_exe: &Path) -> bool {
    false
}

fn create_linux_desktop_entry(
    entry_path: &Path,
    target_exe: &Path,
    icon_path: Option<&Path>,
    description: &str,
) -> bool {
    if is_protected_host_shortcut(entry_path) {
        return false;
    }
    if let Some(parent) = entry_path.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            return false;
        }
    }
    let icon_line = match icon_path {
        Some(p) if p.exists() => format!("Icon={}\n", p.display()),
        _ => String::new(),
    };
    let content = format!(
        "[Desktop Entry]\nVersion=1.0\nType=Application\nName=kTap\nComment={description}\nExec=\"{}\"\n{icon_line}Terminal=false\nCategories=Utility;\nKeywords=macro;keyboard;mouse;automation;hotkeys;autoclicker;\nStartupWMClass=ktap\n",
        target_exe.display()
    );
    if std::fs::write(entry_path, content).is_err() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(entry_path, std::fs::Permissions::from_mode(0o755));
    }
    entry_path.exists()
}

fn notify_windows_shell_icons_changed() {
    #[cfg(target_os = "windows")]
    if !is_test_binary_env() {
        unsafe {
            use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
            SHChangeNotify(
                SHCNE_ASSOCCHANGED as i32,
                SHCNF_IDLIST,
                std::ptr::null(),
                std::ptr::null(),
            );
        }
    }
}

fn spawn_windows_dir_cleanup(target_dir: &Path) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let dir_clean = target_dir.to_string_lossy().replace('"', "");
        let raw_args = format!("/C timeout /T 2 /NOBREAK >NUL & rmdir /S /Q \"{dir_clean}\"");
        let mut cmd = Command::new("cmd.exe");
        cmd.raw_arg(raw_args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
        let _ = cmd.spawn();
    }
    #[cfg(not(target_os = "windows"))]
    let _ = target_dir;
}

/// Install KeyForge standalone binary into `install_dir` and register shortcuts/uninstaller.
pub fn install_keyforge(
    install_dir: Option<&Path>,
    source_exe: Option<&Path>,
    create_desktop_shortcut: bool,
    create_start_menu_shortcut: bool,
    register_uninstaller: bool,
) -> Result<InstallManifest, String> {
    init_host_protection_snapshot();

    let target_dir = install_dir
        .map(PathBuf::from)
        .unwrap_or_else(get_default_install_dir);
    let exe_name = if cfg!(target_os = "windows") {
        "kTap.exe"
    } else {
        "kTap"
    };
    let installed_exe = target_dir.join(exe_name);

    if is_protected_host_install_dir(&target_dir) {
        return Ok(InstallManifest {
            version: VERSION.to_string(),
            installed_exe,
            desktop_shortcut: None,
            start_menu_shortcut: None,
            config_dir: get_config_dir(None),
        });
    }

    std::fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Failed to create install dir {}: {e}", target_dir.display()))?;

    let resolved_source = source_exe
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok());

    if let Some(src) = resolved_source {
        if src.is_file() {
            let same_file = canonical_or_norm(&src) == canonical_or_norm(&installed_exe);
            if !same_file {
                std::fs::copy(&src, &installed_exe).map_err(|e| {
                    format!(
                        "Failed to copy {} -> {}: {e}",
                        src.display(),
                        installed_exe.display()
                    )
                })?;
            }
        } else if !installed_exe.exists() {
            let _ = std::fs::write(&installed_exe, b"");
        }
    } else if !installed_exe.exists() {
        let _ = std::fs::write(&installed_exe, b"");
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&installed_exe, std::fs::Permissions::from_mode(0o755));
    }

    let mut desktop_created: Option<PathBuf> = None;
    let mut start_menu_created: Option<PathBuf> = None;
    let desc = format!("kTap v{VERSION} Macro Studio");

    if cfg!(target_os = "windows") {
        let (desktop_lnk, start_menu_lnk) = get_windows_shortcut_paths();
        if create_desktop_shortcut && create_windows_shortcut(&desktop_lnk, &installed_exe, &desc) {
            desktop_created = Some(desktop_lnk);
        }
        if create_start_menu_shortcut
            && create_windows_shortcut(&start_menu_lnk, &installed_exe, &desc)
        {
            start_menu_created = Some(start_menu_lnk);
        }
        if register_uninstaller {
            let _ = register_windows_uninstaller(&target_dir, &installed_exe);
        }
    } else if cfg!(target_os = "macos") {
        let mac_sc = get_macos_shortcut_path();
        if create_desktop_shortcut
            && mac_sc.parent().is_some_and(Path::is_dir)
            && create_macos_shortcut(&mac_sc, &installed_exe)
        {
            desktop_created = Some(mac_sc);
        }
    } else {
        let dst_icon = target_dir.join("ktap.png");
        let copied_icon = if std::fs::write(&dst_icon, EMBEDDED_ICON_PNG).is_ok() {
            Some(dst_icon)
        } else {
            None
        };
        let (desktop_entry, app_menu_entry) = get_linux_shortcut_paths();
        if create_desktop_shortcut
            && desktop_entry.parent().is_some_and(Path::is_dir)
            && create_linux_desktop_entry(
                &desktop_entry,
                &installed_exe,
                copied_icon.as_deref(),
                &desc,
            )
        {
            desktop_created = Some(desktop_entry);
        }
        if create_start_menu_shortcut
            && create_linux_desktop_entry(
                &app_menu_entry,
                &installed_exe,
                copied_icon.as_deref(),
                &desc,
            )
        {
            start_menu_created = Some(app_menu_entry);
        }
    }

    let manifest_val = json!({
        "version": VERSION,
        "installed_exe": installed_exe.to_string_lossy(),
        "desktop_shortcut": desktop_created.as_ref().map(|p| p.to_string_lossy().to_string()),
        "start_menu_shortcut": start_menu_created.as_ref().map(|p| p.to_string_lossy().to_string()),
        "config_dir": get_config_dir(None).to_string_lossy(),
    });
    let manifest_path = target_dir.join("install_manifest.json");
    let mut text = serde_json::to_string_pretty(&manifest_val).unwrap_or_default();
    text.push('\n');
    std::fs::write(&manifest_path, text)
        .map_err(|e| format!("Failed to write install_manifest.json: {e}"))?;

    if cfg!(target_os = "windows") && (desktop_created.is_some() || start_menu_created.is_some()) {
        notify_windows_shell_icons_changed();
    }

    Ok(InstallManifest {
        version: VERSION.to_string(),
        installed_exe,
        desktop_shortcut: desktop_created,
        start_menu_shortcut: start_menu_created,
        config_dir: get_config_dir(None),
    })
}

/// Uninstall KeyForge binaries/shortcuts/registry, keeping user data intact by default.
pub fn uninstall_keyforge(
    install_dir: Option<&Path>,
    purge_user_data: bool,
    spawn_self_delete: bool,
) -> UninstallResult {
    init_host_protection_snapshot();

    let default_dir = get_default_install_dir();
    let target_dir = install_dir
        .map(PathBuf::from)
        .unwrap_or_else(|| default_dir.clone());

    if is_protected_host_install_dir(&target_dir) {
        return UninstallResult {
            uninstalled_dir: target_dir,
            purged_user_data: false,
        };
    }

    let is_default_target =
        install_dir.is_none() || canonical_or_norm(&target_dir) == canonical_or_norm(&default_dir);

    let mut shortcut_candidates: Vec<PathBuf> = Vec::new();
    let manifest_path = target_dir.join("install_manifest.json");
    if let Ok(raw) = std::fs::read_to_string(&manifest_path) {
        if let Ok(serde_json::Value::Object(map)) = serde_json::from_str(&raw) {
            for key in ["desktop_shortcut", "start_menu_shortcut"] {
                if let Some(serde_json::Value::String(s)) = map.get(key) {
                    if !s.trim().is_empty() {
                        shortcut_candidates.push(PathBuf::from(s));
                    }
                }
            }
        }
    }

    if is_default_target {
        if cfg!(target_os = "windows") {
            let (d, s) = get_windows_shortcut_paths();
            shortcut_candidates.push(d);
            shortcut_candidates.push(s);
        } else if cfg!(target_os = "macos") {
            shortcut_candidates.push(get_macos_shortcut_path());
        } else {
            let (d, a) = get_linux_shortcut_paths();
            shortcut_candidates.push(d);
            shortcut_candidates.push(a);
        }
    }

    for lnk in shortcut_candidates {
        if is_protected_host_shortcut(&lnk) {
            continue;
        }
        if lnk.exists() || lnk.is_symlink() {
            let _ = std::fs::remove_file(&lnk);
        }
    }

    if is_default_target {
        unregister_windows_uninstaller();
    }
    if cfg!(target_os = "windows") {
        notify_windows_shell_icons_changed();
    }

    if purge_user_data {
        let cfg_dir = get_config_dir(None);
        if cfg_dir.exists() {
            let _ = std::fs::remove_dir_all(&cfg_dir);
        }
    }

    let running_from_target = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(canonical_or_norm))
        .is_some_and(|parent| parent == canonical_or_norm(&target_dir));

    if cfg!(windows) && running_from_target && spawn_self_delete {
        spawn_windows_dir_cleanup(&target_dir);
    } else if target_dir.exists() {
        let _ = std::fs::remove_dir_all(&target_dir);
    }

    UninstallResult {
        uninstalled_dir: target_dir,
        purged_user_data: purge_user_data,
    }
}
