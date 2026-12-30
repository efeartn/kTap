use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use ktap::config::{
    delete_custom_preset, get_config_dir, load_active_profile_backup, load_app_config,
    load_custom_presets, migrate_legacy_dir_to, save_active_profile_backup, save_app_config,
    save_custom_preset, AppConfig, ACTIVE_PROFILE_BACKUP_FILENAME, ACTIVE_PROFILE_FILENAME,
    CONFIG_BACKUP_FILENAME, CONFIG_FILENAME, LEGACY_ACTIVE_PROFILE_FILENAME,
};
use ktap::engine::backend::{DryRunBackend, KTAP_EXTRA_INFO};
use ktap::engine::executor::{window_title_matches, ExecutorState, MacroExecutor};
use ktap::engine::hotkeys::GlobalHotkeyManager;
use ktap::engine::recorder::{MacroRecorder, RecorderConfig};
use ktap::installer::{
    init_host_protection_snapshot, install_keyforge, is_protected_host_install_dir,
    is_protected_host_shortcut, is_running_as_setup_installer, uninstall_keyforge,
};
use ktap::models::action::{
    make_key_down, make_key_press, make_mouse_click, make_mouse_scroll, make_repeat_block,
    make_type_text, make_wait, ActionType, ClickType, MouseButton, MoveMode,
};
use ktap::models::dsl::{format_actions_to_dsl, parse_quick_expression};
use ktap::models::keymap::{
    get_key_name_from_vk, is_valid_key_combo, normalize_key_combo, parse_key_combo,
    resolve_single_key,
};
use ktap::models::profile::{
    create_default_profile, get_builtin_presets, MacroProfile, PlaybackSpeed, RepeatMode,
};
use ktap::security::auditor::{audit_at_speed, audit_profile};
use ktap::security::integrity::{
    build_signed_envelope, load_profile_secure, parse_and_verify_envelope, save_profile_secure,
    ENVELOPE_FORMAT_ID,
};
use ktap::security::validator::{validate_profile_complexity, validate_safe_file_path};
use ktap::updater::{
    build_windows_hotswap_command, execute_windows_update_swap, extract_sha256_from_checksum_text,
    get_platform_asset_candidates, is_version_newer, parse_release_payload_value, parse_semver,
    select_platform_asset, validate_https_url,
};
use ktap::{codename_for_version, full_version_label, CODENAME, RELEASE_CODENAMES, VERSION};
use serde_json::json;
use tempfile::TempDir;

#[test]
fn test_version_and_keymap_resolution() {
    assert_eq!(VERSION, "1.4.0");
    assert_eq!(CODENAME, "");
    assert_eq!(full_version_label(), "1.4.0");
    assert_eq!(codename_for_version("v1.4.0"), None);
    assert_eq!(codename_for_version("9.9.9"), None);
    for &(ver, name) in RELEASE_CODENAMES {
        assert_eq!(codename_for_version(ver), Some(name));
    }

    assert_eq!(resolve_single_key("e").unwrap().canonical_name, "E");
    assert_eq!(resolve_single_key("cmd").unwrap().canonical_name, "Win");
    assert_eq!(resolve_single_key("option").unwrap().canonical_name, "Alt");
    assert_eq!(
        resolve_single_key("bksp").unwrap().canonical_name,
        "Backspace"
    );
    assert_eq!(get_key_name_from_vk(0x75), Some("F6"));
    assert_eq!(get_key_name_from_vk(0xA0), Some("Shift"));

    assert_eq!(normalize_key_combo("ctrl+shift+e").unwrap(), "Ctrl+Shift+E");
    assert_eq!(parse_key_combo("Alt+F4").unwrap().len(), 2);
    assert!(is_valid_key_combo("Ctrl+C"));
    assert!(!is_valid_key_combo(""));
    assert!(!is_valid_key_combo("Ctrl+ctrl"));
    assert!(!is_valid_key_combo("Ctrl+Shift+Alt+Win+E")); // > 4 keys
    assert!(resolve_single_key("NoSuchKey_XYZ").is_err());
}

#[test]
fn bracket_keys_and_click_variants_match_playback() {
    let actions = parse_quick_expression(
        "Press [Ctrl+C] -> KeyDown [Shift] -> KeyUp [Shift] -> Repeat 2 { DoubleClick Right -> MouseDown -> Button   Up }"
    ).unwrap();
    assert_eq!(actions[0].key, "Ctrl+C");
    assert_eq!(actions[1].key, "Shift");
    assert_eq!(actions[2].key, "Shift");
    let clicks = &actions[3].sub_actions;
    assert_eq!(clicks[0].button, MouseButton::Right);
    assert_eq!(clicks[0].click_type, ClickType::Double);
    assert_eq!(clicks[1].click_type, ClickType::Down);
    assert_eq!(clicks[2].click_type, ClickType::Up);
    let profile = MacroProfile {
        actions,
        inter_cycle_delay_ms: 10,
        ..Default::default()
    };
    assert_eq!(profile.total_cycle_wait_ms(), 25 + 2 * 90 + 10);
    let click = parse_quick_expression("DoubleClick Right at (80, 20) (hold 120ms)").unwrap();
    let roundtrip = parse_quick_expression(&format_actions_to_dsl(&click)).unwrap();
    assert_eq!(roundtrip[0].hold_ms, 120);
    assert_eq!(roundtrip[0].click_type, ClickType::Double);
    assert_eq!(roundtrip[0].x, Some(80));
    assert!(parse_quick_expression("Click (hold 60001ms)").is_err());
    assert!(parse_quick_expression("Wait 25ms ±999999999999999999999").is_err());
}

#[test]
fn test_actions_dsl_and_presets_roundtrip() {
    let expr = "Press E -> Wait 200ms ±10ms -> Click -> Press 1";
    let parsed = parse_quick_expression(expr).unwrap();
    assert_eq!(parsed.len(), 4);
    assert_eq!(parsed[0].action_type, ActionType::KeyPress);
    assert_eq!(parsed[0].key, "E");
    assert_eq!(parsed[1].wait_ms, 200);
    assert_eq!(parsed[1].jitter_ms, 10);
    assert_eq!(parsed[2].action_type, ActionType::MouseClick);
    assert_eq!(parsed[3].key, "1");

    let formatted = format_actions_to_dsl(&parsed);
    let reparsed = parse_quick_expression(&formatted).unwrap();
    assert_eq!(reparsed.len(), 4);

    let nested = parse_quick_expression(
        "Repeat 3 { Press F -> Wait 120ms ±15ms } -> Right Click at (640, 480) -> Move Relative (+10, -5) -> Scroll Down 3",
    )
    .unwrap();
    assert_eq!(nested.len(), 4);
    assert_eq!(nested[0].action_type, ActionType::RepeatBlock);
    assert_eq!(nested[0].repeat_count, 3);
    assert_eq!(nested[1].button, MouseButton::Right);
    assert_eq!(nested[1].x, Some(640));
    assert_eq!(nested[2].move_mode, MoveMode::Relative);
    assert_eq!(nested[3].scroll_dy, -3);

    let trailing_rel = parse_quick_expression("Move (+120, -40) rel -> Move (500, 500)").unwrap();
    assert_eq!(trailing_rel.len(), 2);
    assert_eq!(trailing_rel[0].move_mode, MoveMode::Relative);
    assert_eq!(trailing_rel[0].x, Some(120));
    assert_eq!(trailing_rel[0].y, Some(-40));
    assert_eq!(trailing_rel[1].move_mode, MoveMode::Absolute);
    assert_eq!(trailing_rel[1].x, Some(500));
    assert_eq!(trailing_rel[1].y, Some(500));

    // Validation boundaries
    assert!(make_wait(0, 0, "").is_err());
    assert!(make_mouse_scroll(0, 0, "").is_err());
    assert!(
        make_mouse_click(MouseButton::Left, ClickType::Single, Some(10), None, 25, "").is_err()
    );
    assert!(parse_quick_expression("Repeat 2 { Wait 10ms ").is_err());
    assert!(parse_quick_expression("Press E }").is_err());
    assert!(parse_quick_expression("Click )").is_err());

    // Presets
    let presets = get_builtin_presets();
    assert_eq!(presets.len(), 5);
    for mut p in presets {
        assert!(p.validate().is_ok());
    }
}

#[test]
fn test_sha256_python_v1_parity_and_security_guards() {
    // Legacy signed JSON generated by Python v1.6.1 must verify byte-for-byte in kTap
    let golden_legacy_json = r#"{"keyforge_format": "kfmacro-v1", "integrity_sha256": "b88166d8df2bdfd1bda7f9bd71c777e9078621c7eebe10083746e66ed407d5cd", "profile": {"schema_version": "1.0", "name": "Action Loop (E -> 200ms -> Click -> 1)", "description": "Classic action combo: Press E -> Wait 200ms -> Left Click -> Press 1", "repeat_mode": "infinite", "repeat_count": 10, "repeat_duration_s": 30.0, "inter_cycle_delay_ms": 100, "start_stop_hotkey": "F6", "panic_hotkey": "F12", "record_hotkey": "F7", "created_at": "2026-11-27T14:29:18+00:00", "updated_at": "2026-11-27T14:29:18+00:00", "actions": [{"id": "97a583d4304b", "action_type": "key_press", "enabled": true, "label": "Interact", "key": "E", "hold_ms": 25}, {"id": "fd8d4e4bb87c", "action_type": "wait", "enabled": true, "label": "Animation Delay", "wait_ms": 200, "jitter_ms": 10}, {"id": "e6a8daf6c9f1", "action_type": "mouse_click", "enabled": true, "label": "Primary Attack / Confirm", "button": "left", "click_type": "single", "hold_ms": 25, "x": null, "y": null}, {"id": "86989c6a3edc", "action_type": "wait", "enabled": true, "label": "Post-Click Pause", "wait_ms": 100, "jitter_ms": 5}, {"id": "4db7dcefa4ea", "action_type": "key_press", "enabled": true, "label": "Equip Slot 1", "key": "1", "hold_ms": 25}]}}"#;

    let (profile, verified) = parse_and_verify_envelope(golden_legacy_json.as_bytes(), true)
        .expect("Rust verifier must match legacy canonical SHA-256 byte-for-byte!");
    assert!(verified);
    assert_eq!(profile.actions.len(), 5);

    // Tampered payload rejected
    let tampered = golden_legacy_json.replace("\"wait_ms\": 200", "\"wait_ms\": 201");
    assert!(parse_and_verify_envelope(tampered.as_bytes(), true).is_err());

    // Envelope signature requirement & unknown field injection
    let unsigned = json!({"name": "Test", "actions": []});
    assert!(parse_and_verify_envelope(unsigned.to_string().as_bytes(), true).is_err());
    let injected = json!({
        "ktap_format": ENVELOPE_FORMAT_ID,
        "integrity_sha256": "a".repeat(64),
        "evil_field": 1,
        "profile": {"name": "X", "actions": []}
    });
    assert!(parse_and_verify_envelope(injected.to_string().as_bytes(), true).is_err());

    // Float/Bool coercion rejected
    let bad_bool = json!({
        "name": "Bad",
        "repeat_count": true,
        "actions": []
    });
    assert!(parse_and_verify_envelope(bad_bool.to_string().as_bytes(), false).is_err());

    // Billion-laughs nested repeat DoS bomb rejected
    let mut bomb = MacroProfile::default();
    let leaf = make_repeat_block(100, vec![make_key_press("E", 10, "").unwrap()], "").unwrap();
    let mid = make_repeat_block(100, vec![leaf], "").unwrap();
    let outer = make_repeat_block(100, vec![mid], "").unwrap(); // 1,000,000 > 100,000
    bomb.actions = vec![outer];
    assert!(validate_profile_complexity(&mut bomb).is_err());

    // File path guards
    assert!(validate_safe_file_path(Path::new("C:\\tmp\\evil.txt"), false).is_err());
    assert!(validate_safe_file_path(Path::new("C:\\tmp\\CON.json"), false).is_err());
    assert!(validate_safe_file_path(Path::new("C:\\tmp\\stream.json:hidden"), false).is_err());

    // Save & load secure .ktap.json file round-trip
    let tmp = TempDir::new().unwrap();
    let file_path = tmp.path().join("signed.ktap.json");
    let mut prof = create_default_profile();
    save_profile_secure(&mut prof, &file_path).unwrap();
    let (reloaded, sig_ok) = load_profile_secure(&file_path, true).unwrap();
    assert!(sig_ok);
    assert_eq!(reloaded.name, prof.name);
    let env = build_signed_envelope(&mut prof).unwrap();
    assert_eq!(env["ktap_format"], ENVELOPE_FORMAT_ID);
    assert!(prof.to_payload_value().get("target_window").is_none());

    // Profile with target_window validates, signs, and reloads cleanly
    let tw_path = tmp.path().join("target_locked.ktap.json");
    let mut tw_prof = MacroProfile {
        target_window: Some("  Notepad  ".to_string()),
        ..create_default_profile()
    };
    save_profile_secure(&mut tw_prof, &tw_path).unwrap();
    let (tw_loaded, tw_sig_ok) = load_profile_secure(&tw_path, true).unwrap();
    assert!(tw_sig_ok);
    assert_eq!(tw_loaded.target_window.as_deref(), Some("Notepad"));
}

#[test]
fn test_security_auditor_findings() {
    let mut p = create_default_profile();
    assert!(audit_profile(&p).is_clean());

    // Split KeyDown + right-hand modifier dangerous combo (KT-SEC-003) + KT-SEC-002 + KT-SEC-001
    p.repeat_mode = RepeatMode::Count;
    p.repeat_count = 5;
    p.inter_cycle_delay_ms = 0;
    p.actions = vec![
        make_key_down("RWin", "").unwrap(),
        make_key_press("R", 0, "").unwrap(),
        make_key_press("F6", 0, "").unwrap(),
    ];
    let rep = audit_profile(&p);
    assert!(rep.has_critical());
    assert!(rep.has_warnings());
    let codes: Vec<&str> = rep.findings.iter().map(|f| f.code.as_str()).collect();
    assert!(codes.contains(&"KT-SEC-001"));
    assert!(codes.contains(&"KT-SEC-002"));
    assert!(codes.contains(&"KT-SEC-003"));
    assert!(codes.contains(&"KT-SEC-005"));
}

#[test]
fn playback_speed_scales_nested_timing_and_audit_without_editing_the_profile() {
    for raw in ["0", "-1", "0.24", "4.01", "NaN", "inf", "fast"] {
        assert!(raw.parse::<PlaybackSpeed>().is_err());
    }
    let fast = PlaybackSpeed::new(4.0).unwrap();
    let slow = PlaybackSpeed::new(0.25).unwrap();
    let mut profile = MacroProfile {
        repeat_mode: RepeatMode::Count,
        repeat_count: 2,
        inter_cycle_delay_ms: 80,
        actions: parse_quick_expression("Repeat 2 { Wait 100ms -> Press E (hold 20ms) }").unwrap(),
        ..Default::default()
    };
    let original = profile.to_payload_value();
    let base = profile.total_cycle_wait_ms() as f64;
    assert_eq!(fast.scale_ms(base), 80.0);
    assert_eq!(slow.scale_ms(base), 1280.0);
    let engine = MacroExecutor::new(Arc::new(DryRunBackend::default()), 1.0, Some(1));
    engine.set_playback_speed(fast).unwrap();
    let result = engine.run_blocking(profile.clone()).unwrap();
    assert_eq!(result.cycles_completed, 2);
    assert!(result.elapsed_seconds >= 0.13);
    assert_eq!(profile.to_payload_value(), original);
    profile.actions = parse_quick_expression("Click").unwrap();
    profile.inter_cycle_delay_ms = 0;
    assert!(audit_profile(&profile).is_clean());
    assert!(audit_at_speed(&profile, fast)
        .findings
        .iter()
        .any(|f| f.code == "KT-SEC-004"));
}

#[test]
fn test_executor_panic_killswitch_and_recorder() {
    let backend = Arc::new(DryRunBackend::default());
    let executor = MacroExecutor::new(backend.clone(), 0.01, Some(42));
    let mut p = create_default_profile();
    p.repeat_mode = RepeatMode::Count;
    p.repeat_count = 2;
    let telem = executor.run_blocking(p).unwrap();
    assert_eq!(telem.state, ExecutorState::Idle);
    assert_eq!(telem.cycles_completed, 2);
    assert!(backend.held_keys().is_empty());
    assert!(backend.held_buttons().is_empty());

    // Panic abort releases held Shift and Left mouse button
    let backend2 = Arc::new(DryRunBackend::default());
    let exec2 = MacroExecutor::new(backend2.clone(), 1.0, None);
    let mut hold_prof = MacroProfile {
        repeat_mode: RepeatMode::Infinite,
        inter_cycle_delay_ms: 100,
        actions: vec![
            make_key_down("Shift", "").unwrap(),
            make_mouse_click(MouseButton::Left, ClickType::Down, None, None, 25, "").unwrap(),
            make_wait(5000, 0, "").unwrap(),
        ],
        ..MacroProfile::default()
    };
    hold_prof.validate().unwrap();
    assert!(exec2.start(hold_prof).unwrap());
    assert!(exec2
        .set_playback_speed(PlaybackSpeed::new(2.0).unwrap())
        .is_err());
    std::thread::sleep(Duration::from_millis(60));
    exec2.panic_abort(Duration::from_millis(500));
    assert_eq!(exec2.telemetry().state, ExecutorState::PanicAborted);
    assert!(backend2.held_keys().is_empty());
    assert!(backend2.held_buttons().is_empty());

    // Duration limit clamps long mid-cycle Wait cleanly without overrunning
    let backend_dur = Arc::new(DryRunBackend::default());
    let exec_dur = MacroExecutor::new(backend_dur.clone(), 1.0, None);
    exec_dur
        .set_playback_speed(PlaybackSpeed::new(0.25).unwrap())
        .unwrap();
    let mut dur_prof = MacroProfile {
        repeat_mode: RepeatMode::Duration,
        repeat_duration_s: 0.15,
        inter_cycle_delay_ms: 0,
        actions: vec![
            make_key_down("Shift", "").unwrap(),
            make_wait(5000, 0, "").unwrap(),
            make_key_press("E", 25, "").unwrap(),
        ],
        ..MacroProfile::default()
    };
    dur_prof.validate().unwrap();
    let started = std::time::Instant::now();
    let dur_telem = exec_dur.run_blocking(dur_prof).unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "Duration mode overran repeat_duration_s: {:?}",
        started.elapsed()
    );
    assert_eq!(dur_telem.state, ExecutorState::Idle);
    assert!(backend_dur.held_keys().is_empty());
    assert!(!backend_dur.events().iter().any(|e| e.target == "E"));

    // Window title matcher edge cases
    assert!(window_title_matches("", None));
    assert!(window_title_matches("   ", Some("Anything")));
    assert!(!window_title_matches("Minecraft", None));
    assert!(window_title_matches(
        "minecraft",
        Some("Minecraft 1.21 - Survival")
    ));
    assert!(!window_title_matches("Minecraft", Some("Discord")));

    // Active-Window Target Lock pauses while unfocused, releases held keys, and resumes on focus
    let focus_title = Arc::new(std::sync::Mutex::new(Some("Discord".to_string())));
    let focus_ref = Arc::clone(&focus_title);
    let backend_lock = Arc::new(DryRunBackend::default());
    let exec_lock = MacroExecutor::new(backend_lock.clone(), 0.05, None);
    exec_lock.set_window_title_provider(move || focus_ref.lock().unwrap().clone());
    let mut lock_prof = MacroProfile {
        repeat_mode: RepeatMode::Count,
        repeat_count: 1,
        inter_cycle_delay_ms: 0,
        target_window: Some("Minecraft".to_string()),
        actions: vec![make_key_press("E", 10, "").unwrap()],
        ..MacroProfile::default()
    };
    lock_prof.validate().unwrap();
    assert!(exec_lock.start(lock_prof).unwrap());

    let wait_deadline = std::time::Instant::now() + Duration::from_secs(2);
    while exec_lock.telemetry().state != ExecutorState::PausedTarget
        && std::time::Instant::now() < wait_deadline
    {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(exec_lock.telemetry().state, ExecutorState::PausedTarget);
    assert!(exec_lock.is_running());
    assert_eq!(exec_lock.telemetry().actions_executed, 0);
    assert!(backend_lock.events().is_empty());

    *focus_title.lock().unwrap() = Some("Minecraft 1.21".to_string());
    let done_deadline = std::time::Instant::now() + Duration::from_secs(2);
    while exec_lock.is_running() && std::time::Instant::now() < done_deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    let lock_telem = exec_lock.telemetry();
    assert_eq!(lock_telem.state, ExecutorState::Idle);
    assert_eq!(lock_telem.cycles_completed, 1);
    assert!(backend_lock.events().iter().any(|e| e.target == "E"));
    assert!(backend_lock.held_keys().is_empty());

    // Mid-hold Alt-Tab immediately releases held Shift on entering PausedTarget
    let backend_mid = Arc::new(DryRunBackend::default());
    let backend_mid_probe = Arc::clone(&backend_mid);
    let resume_focus = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let resume_probe = Arc::clone(&resume_focus);
    let exec_mid = MacroExecutor::new(backend_mid.clone(), 0.05, None);
    exec_mid.set_window_title_provider(move || {
        if backend_mid_probe.held_keys().contains("Shift")
            && !resume_probe.load(std::sync::atomic::Ordering::SeqCst)
        {
            Some("Discord".to_string())
        } else {
            Some("Minecraft".to_string())
        }
    });
    let mut mid_prof = MacroProfile {
        repeat_mode: RepeatMode::Count,
        repeat_count: 1,
        inter_cycle_delay_ms: 0,
        target_window: Some("Minecraft".to_string()),
        actions: vec![
            make_key_down("Shift", "").unwrap(),
            make_wait(10, 0, "").unwrap(),
            make_key_press("E", 10, "").unwrap(),
        ],
        ..MacroProfile::default()
    };
    mid_prof.validate().unwrap();
    assert!(exec_mid.start(mid_prof).unwrap());

    let mid_deadline = std::time::Instant::now() + Duration::from_secs(2);
    while exec_mid.telemetry().state != ExecutorState::PausedTarget
        && std::time::Instant::now() < mid_deadline
    {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(exec_mid.telemetry().state, ExecutorState::PausedTarget);
    assert!(backend_mid.held_keys().is_empty());
    assert!(!backend_mid.events().iter().any(|e| e.target == "E"));

    resume_focus.store(true, std::sync::atomic::Ordering::SeqCst);
    let mid_done = std::time::Instant::now() + Duration::from_secs(2);
    while exec_mid.is_running() && std::time::Instant::now() < mid_done {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(exec_mid.telemetry().state, ExecutorState::Idle);
    assert!(backend_mid.events().iter().any(|e| e.target == "E"));
    assert!(backend_mid.held_keys().is_empty());

    // Recorder coalescing & synthetic ignore
    let rec = MacroRecorder::new(RecorderConfig {
        max_recorded_steps: 3,
        ..RecorderConfig::default()
    });
    rec.set_ignored_hotkeys(&["F7", "F12", "Ctrl+F6"]);
    rec.start(false);
    // Synthetic events must be ignored
    rec.feed_key_event(0x45, true, Some(0.1), KTAP_EXTRA_INFO);
    rec.feed_key_event(0x45, false, Some(0.15), KTAP_EXTRA_INFO);
    // Orphan key-up must be ignored
    rec.feed_key_event(0x41, false, Some(0.2), 0);
    // Single hotkey F7 must be ignored
    rec.feed_key_event(0x76, true, Some(0.25), 0);
    // Real key tap coalesces into KEY_PRESS on final cap slot!
    rec.feed_key_event(0x45, true, Some(0.30), 0);
    rec.feed_key_event(0x45, false, Some(0.35), 0);
    let actions = rec.stop();
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].action_type, ActionType::KeyPress);
    assert_eq!(actions[0].key, "E");

    // Hotkey manager registration & test trigger
    let hk = GlobalHotkeyManager::default();
    let fired = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let f2 = Arc::clone(&fired);
    hk.register("panic", "Ctrl+F12", move || {
        f2.store(true, std::sync::atomic::Ordering::SeqCst);
    })
    .unwrap();
    assert!(hk.trigger_for_test("panic"));
    assert!(fired.load(std::sync::atomic::Ordering::SeqCst));
}

#[test]
fn test_config_persistence_backup_and_legacy_migration() {
    let tmp = TempDir::new().unwrap();
    let dir = tmp.path();

    let cfg = AppConfig {
        ui_mode: "studio".to_string(),
        start_countdown_sec: 3,
        ..AppConfig::default()
    };
    save_app_config(&cfg, Some(dir)).unwrap();
    let loaded = load_app_config(Some(dir));
    assert_eq!(loaded.ui_mode, "studio");
    assert_eq!(loaded.start_countdown_sec, 3);

    // Save second valid config -> rotates first into .bak, then corrupt primary -> recovers valid .bak
    let cfg2 = AppConfig {
        ui_mode: "simple".to_string(),
        start_countdown_sec: 5,
        ..AppConfig::default()
    };
    save_app_config(&cfg2, Some(dir)).unwrap();
    std::fs::write(dir.join(CONFIG_FILENAME), b"{corrupt json!!!").unwrap();
    assert!(dir.join(CONFIG_BACKUP_FILENAME).is_file());
    let recovered = load_app_config(Some(dir));
    assert_eq!(recovered.start_countdown_sec, 3);

    // Active profile signed backup & recovery
    let mut prof = create_default_profile();
    save_active_profile_backup(&mut prof, Some(dir)).unwrap();
    save_active_profile_backup(&mut prof, Some(dir)).unwrap();
    std::fs::write(dir.join(ACTIVE_PROFILE_FILENAME), b"tampered").unwrap();
    assert!(dir.join(ACTIVE_PROFILE_BACKUP_FILENAME).is_file());
    assert!(load_active_profile_backup(Some(dir)).is_some());

    // Custom presets CRUD
    let mut custom = MacroProfile {
        name: "Farm Combo v2!".to_string(),
        ..create_default_profile()
    };
    save_custom_preset(&mut custom, Some(dir)).unwrap();
    assert!(load_custom_presets(Some(dir)).contains_key("Farm Combo v2!"));
    assert!(delete_custom_preset("Farm Combo v2!", Some(dir)));
    assert!(load_custom_presets(Some(dir)).is_empty());

    // Legacy KeyForge -> kTap non-destructive config directory migration
    let legacy_src = tmp.path().join("legacy_keyforge");
    let new_dst = tmp.path().join("new_ktap");
    std::fs::create_dir_all(legacy_src.join("presets")).unwrap();
    save_app_config(&cfg, Some(&legacy_src)).unwrap();
    let mut legacy_prof = create_default_profile();
    save_profile_secure(
        &mut legacy_prof,
        &legacy_src.join(LEGACY_ACTIVE_PROFILE_FILENAME),
    )
    .unwrap();
    save_custom_preset(
        &mut MacroProfile {
            name: "Legacy Preset".to_string(),
            ..create_default_profile()
        },
        Some(&legacy_src),
    )
    .unwrap();

    assert!(migrate_legacy_dir_to(&legacy_src, &new_dst));
    assert!(new_dst.join(CONFIG_FILENAME).is_file());
    assert!(new_dst.join(ACTIVE_PROFILE_FILENAME).is_file());
    assert!(legacy_src.join(CONFIG_FILENAME).is_file()); // non-destructive copy
    assert_eq!(load_app_config(Some(&new_dst)).ui_mode, "studio");
    assert!(load_active_profile_backup(Some(&new_dst)).is_some());
    assert!(load_custom_presets(Some(&new_dst)).contains_key("Legacy Preset"));
    // Idempotent: second call when destination already exists must do nothing
    assert!(!migrate_legacy_dir_to(&legacy_src, &new_dst));

    // Unisolated dir resolution still honors custom path override
    let _ = get_config_dir(Some(dir));

    // AppConfig preset_hotkeys roundtrip, control-hotkey conflict filter & combo deduplication
    let mut hk_cfg = AppConfig::default();
    hk_cfg
        .preset_hotkeys
        .insert("Alpha".to_string(), "f8".to_string());
    hk_cfg
        .preset_hotkeys
        .insert("Beta".to_string(), "F8".to_string()); // duplicate combo with Alpha
    hk_cfg
        .preset_hotkeys
        .insert("Conflict".to_string(), "F6".to_string()); // collides with start_stop_hotkey
    hk_cfg
        .preset_hotkeys
        .insert("My Farm".to_string(), "ctrl+f1".to_string());
    save_app_config(&hk_cfg, Some(dir)).unwrap();
    let hk_loaded = load_app_config(Some(dir));
    assert_eq!(
        hk_loaded.preset_hotkeys.get("Alpha").map(String::as_str),
        Some("F8")
    );
    assert!(!hk_loaded.preset_hotkeys.contains_key("Beta"));
    assert!(!hk_loaded.preset_hotkeys.contains_key("Conflict"));
    assert_eq!(
        hk_loaded.preset_hotkeys.get("My Farm").map(String::as_str),
        Some("Ctrl+F1")
    );
}

#[test]
fn test_updater_semver_assets_and_windows_hotswap() {
    assert_eq!(parse_semver("v1.0.0").unwrap().major, 1);
    assert!(is_version_newer("0.9.0", "1.0.0").unwrap());
    assert!(is_version_newer("1.0.0-rc.1", "1.0.0").unwrap());
    assert!(!is_version_newer("1.0.0", "1.0.0").unwrap());

    assert!(validate_https_url("https://github.com/efeartn/kTap").is_ok());
    assert!(validate_https_url("http://github.com/efeartn/kTap").is_err());
    assert!(validate_https_url("https://evil.com/\nLocation").is_err());

    let assets = vec![
        json!({"name": "kTap-Setup-Windows-x64.exe", "browser_download_url": "https://example.com/s.exe", "size": 100}),
        json!({"name": "kTap-Windows-x64.exe", "browser_download_url": "https://example.com/w.exe", "size": 100}),
        json!({"name": "kTap-macOS-arm64", "browser_download_url": "https://example.com/m", "size": 100}),
        json!({"name": "kTap-Linux-x64", "browser_download_url": "https://example.com/l", "size": 100}),
    ];
    let picked_win = select_platform_asset(
        &assets,
        &get_platform_asset_candidates(Some("windows"), Some("amd64")),
    )
    .unwrap();
    assert_eq!(picked_win["name"], "kTap-Windows-x64.exe");
    let picked_mac = select_platform_asset(
        &assets,
        &get_platform_asset_candidates(Some("macos"), Some("aarch64")),
    )
    .unwrap();
    assert_eq!(picked_mac["name"], "kTap-macOS-arm64");
    let picked_lin = select_platform_asset(
        &assets,
        &get_platform_asset_candidates(Some("linux"), Some("x86_64")),
    )
    .unwrap();
    assert_eq!(picked_lin["name"], "kTap-Linux-x64");

    assert_eq!(
        extract_sha256_from_checksum_text(
            &format!("{}  kTap-Windows-x64.exe\n", "a".repeat(64)),
            "kTap-Windows-x64.exe",
            true
        ),
        Some("a".repeat(64))
    );

    let payload = json!({
        "tag_name": "v9.9.9",
        "html_url": "https://github.com/efeartn/kTap/releases/tag/v9.9.9",
        "assets": assets
    });
    let rel = parse_release_payload_value(&payload, "1.0.0", None).unwrap();
    assert!(rel.is_update_available);

    // Non-destructive staged native Rust hot-swap verification (zero PowerShell)
    let stage_bin = Path::new(r"C:\Users\O'Connor & Co\Programs\kTap\kTap.exe.new");
    let cmd = build_windows_hotswap_command(
        stage_bin,
        Path::new(r"C:\Users\O'Connor & Co\updates\kTap-Windows-x64.exe"),
        Path::new(r"C:\Users\O'Connor & Co\Programs\kTap\kTap.exe"),
        12345,
    )
    .unwrap();
    assert_eq!(cmd[1], "--finish-update");
    assert!(cmd.iter().any(|a| a == "12345"));

    if cfg!(target_os = "windows") {
        let tmp = TempDir::new().unwrap();
        let app_dir = tmp.path().join("app");
        std::fs::create_dir_all(&app_dir).unwrap();
        let target_exe = app_dir.join("kTap.exe");
        let backup_exe = app_dir.join("kTap.exe.old");
        let new_bin = tmp.path().join("updates").join("kTap-Windows-x64.exe");
        std::fs::create_dir_all(new_bin.parent().unwrap()).unwrap();

        std::fs::write(&target_exe, b"MZ-ORIG").unwrap();
        std::fs::write(&backup_exe, b"MZ-STALE-OLD").unwrap();

        // Missing new binary must never delete TargetExe
        let err_missing = execute_windows_update_swap(&new_bin, &target_exe, 0, false);
        assert!(err_missing.is_err());
        assert_eq!(std::fs::read(&target_exe).unwrap(), b"MZ-ORIG");

        // Happy path swaps cleanly and cleans .old / .staging / source binary
        std::fs::write(&new_bin, b"MZ-NEW-V100").unwrap();
        execute_windows_update_swap(&new_bin, &target_exe, 0, false).unwrap();
        assert_eq!(std::fs::read(&target_exe).unwrap(), b"MZ-NEW-V100");
        assert!(!backup_exe.exists());
        assert!(!app_dir.join("kTap.exe.staging").exists());
        assert!(!new_bin.exists());
    }
}

#[test]
fn test_installer_host_protection_and_cli_binary() {
    init_host_protection_snapshot();

    // Verify setup binary name detection
    assert!(is_running_as_setup_installer(Some(
        "C:\\Downloads\\kTap-Setup-Windows-x64.exe"
    )));
    assert!(!is_running_as_setup_installer(Some(
        "C:\\Apps\\kTap-Windows-x64.exe"
    )));

    // Verify custom dir install & uninstall does not disturb host paths
    let tmp = TempDir::new().unwrap();
    let custom_dir = tmp.path().join("custom_install");
    let src_exe = tmp.path().join("kTap-Setup-Windows-x64.exe");
    std::fs::write(&src_exe, b"MZ-BIN").unwrap();
    let manifest =
        install_keyforge(Some(&custom_dir), Some(&src_exe), false, false, false).unwrap();
    assert!(manifest.installed_exe.is_file());
    assert!(custom_dir.join("install_manifest.json").is_file());

    // Simulate stale pre-update manifest (e.g. 1.0.0) and confirm sync_installed_metadata refreshes it
    let manifest_path = custom_dir.join("install_manifest.json");
    let stale_manifest = serde_json::json!({
        "version": "1.0.0",
        "installed_exe": manifest.installed_exe.to_string_lossy(),
        "desktop_shortcut": "C:\\Users\\Example\\Desktop\\kTap.lnk",
        "start_menu_shortcut": null,
        "config_dir": "C:\\Users\\Example\\AppData\\Roaming\\kTap",
    });
    std::fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&stale_manifest).unwrap(),
    )
    .unwrap();
    assert!(ktap::installer::sync_installed_metadata(
        &manifest.installed_exe
    ));
    let refreshed: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap();
    assert_eq!(refreshed["version"].as_str(), Some(VERSION));
    assert_eq!(
        refreshed["desktop_shortcut"].as_str(),
        Some("C:\\Users\\Example\\Desktop\\kTap.lnk")
    );
    // Idempotent on second call
    assert!(!ktap::installer::sync_installed_metadata(
        &manifest.installed_exe
    ));

    // Portable directory without manifest must not be touched
    let portable_dir = tmp.path().join("portable");
    std::fs::create_dir_all(&portable_dir).unwrap();
    let portable_exe = portable_dir.join("kTap-Windows-x64.exe");
    std::fs::write(&portable_exe, b"MZ-PORTABLE").unwrap();
    assert!(!ktap::installer::sync_installed_metadata(&portable_exe));
    assert!(!portable_dir.join("install_manifest.json").exists());

    let res = uninstall_keyforge(Some(&custom_dir), false, false);
    assert!(!res.purged_user_data);
    assert!(!custom_dir.exists());

    // Host guards are active under test runner
    assert!(is_protected_host_install_dir(
        &ktap::installer::get_default_install_dir()
    ));
    let (desk, start) = ktap::installer::get_windows_shortcut_paths();
    assert!(is_protected_host_shortcut(&desk));
    assert!(is_protected_host_shortcut(&start));

    // Smoke-test compiled binary CLI flags
    let exe = env!("CARGO_BIN_EXE_ktap");
    let v_out = Command::new(exe).arg("--version").output().unwrap();
    assert!(v_out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&v_out.stdout).trim(),
        format!("kTap {}", full_version_label())
    );

    let wl_out = Command::new(exe).arg("--wayland-setup").output().unwrap();
    assert!(wl_out.status.success());
    assert!(String::from_utf8_lossy(&wl_out.stdout).contains("/dev/uinput"));

    let exported = tmp.path().join("exported.ktap.json");
    let exp_out = Command::new(exe)
        .args(["--export-default", &exported.to_string_lossy()])
        .output()
        .unwrap();
    assert!(exp_out.status.success());
    assert!(exported.is_file());

    let audit_out = Command::new(exe)
        .args(["--profile", &exported.to_string_lossy(), "--audit"])
        .output()
        .unwrap();
    assert!(audit_out.status.success());

    let dry_out = Command::new(exe)
        .args([
            "--expr",
            "Press E -> Wait 50ms -> Click -> Press 1",
            "--repeat",
            "2",
            "--dry-run",
        ])
        .output()
        .unwrap();
    assert!(dry_out.status.success());
    assert!(String::from_utf8_lossy(&dry_out.stdout).contains("cycles=2"));
}

#[cfg(target_os = "linux")]
#[test]
fn test_linux_wayland_uinput_mapping_and_fallback() {
    use ktap::engine::backend::InputBackend;
    use ktap::engine::platform::wayland_udev_setup_command;
    use ktap::engine::platform_linux_wayland::{
        mouse_button_to_evdev, vk_to_linux_evdev_key, LinuxWaylandUinputBackend,
    };

    assert!(wayland_udev_setup_command().contains("99-ktap-uinput.rules"));
    assert_eq!(vk_to_linux_evdev_key(0x1B), Some(1)); // Esc
    assert_eq!(vk_to_linux_evdev_key(0x45), Some(18)); // E
    assert_eq!(vk_to_linux_evdev_key(0x11), Some(29)); // LeftCtrl
    assert_eq!(vk_to_linux_evdev_key(0x75), Some(64)); // F6
    assert_eq!(vk_to_linux_evdev_key(0x7B), Some(88)); // F12
    assert_eq!(vk_to_linux_evdev_key(0x5B), Some(125)); // Super / Win
    assert_eq!(mouse_button_to_evdev(MouseButton::Left), 0x110);
    assert_eq!(mouse_button_to_evdev(MouseButton::Right), 0x111);

    // Must initialize safely without panicking even inside headless CI without /dev/uinput.
    let backend = LinuxWaylandUinputBackend::new();
    let e_key = resolve_single_key("E").unwrap();
    backend.key_down(e_key);
    backend.key_up(e_key);
    backend.move_cursor(120, 240, false);
    assert_eq!(backend.get_cursor_pos(), (120, 240));
    backend.scroll(0, -3);
    backend.close();
}

#[test]
fn test_hotkey_chord_disambiguation_and_unconditional_panic() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let mgr = GlobalHotkeyManager::default();
    let start_hits = Arc::new(AtomicUsize::new(0));
    let preset_f6_hits = Arc::new(AtomicUsize::new(0));
    let panic_hits = Arc::new(AtomicUsize::new(0));
    let preset_f12_hits = Arc::new(AtomicUsize::new(0));

    let s = Arc::clone(&start_hits);
    mgr.register("start_stop", "F6", move || {
        s.fetch_add(1, Ordering::SeqCst);
    })
    .unwrap();

    let p1 = Arc::clone(&preset_f6_hits);
    mgr.register("preset:Alpha", "Ctrl+F6", move || {
        p1.fetch_add(1, Ordering::SeqCst);
    })
    .unwrap();

    let pan = Arc::clone(&panic_hits);
    mgr.register("panic", "F12", move || {
        pan.fetch_add(1, Ordering::SeqCst);
    })
    .unwrap();

    let p2 = Arc::clone(&preset_f12_hits);
    mgr.register("preset:Beta", "Ctrl+F12", move || {
        p2.fetch_add(1, Ordering::SeqCst);
    })
    .unwrap();

    // Pressing Ctrl+F6 (using left Ctrl 0xA2 + F6 0x75) fires ONLY preset:Alpha, suppressing F6
    mgr.poll_once_with(|vk| vk == 0xA2 || vk == 0x75);
    assert_eq!(preset_f6_hits.load(Ordering::SeqCst), 1);
    assert_eq!(start_hits.load(Ordering::SeqCst), 0);

    // Releasing Ctrl while F6 remains held must NOT fire start_stop
    mgr.poll_once_with(|vk| vk == 0x75);
    assert_eq!(preset_f6_hits.load(Ordering::SeqCst), 1);
    assert_eq!(start_hits.load(Ordering::SeqCst), 0);

    // Full release then solo F6 fires start_stop
    mgr.poll_once_with(|_| false);
    mgr.poll_once_with(|vk| vk == 0x75);
    assert_eq!(start_hits.load(Ordering::SeqCst), 1);
    mgr.poll_once_with(|_| false);

    // Pressing Ctrl+F12 fires BOTH preset:Beta and unconditional panic
    mgr.poll_once_with(|vk| vk == 0x11 || vk == 0x7B);
    assert_eq!(preset_f12_hits.load(Ordering::SeqCst), 1);
    assert_eq!(panic_hits.load(Ordering::SeqCst), 1);
    mgr.poll_once_with(|_| false);

    // Pressing Shift+F12 still triggers panic unconditionally
    mgr.poll_once_with(|vk| vk == 0x10 || vk == 0x7B);
    assert_eq!(panic_hits.load(Ordering::SeqCst), 2);
}

#[test]
fn test_type_text_dsl_integrity_and_dry_run_execution() {
    let expr = r#"Type "a->b, \"c\"" (delay 20ms) -> Press Enter"#;
    let parsed = parse_quick_expression(expr).unwrap();
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].action_type, ActionType::TypeText);
    assert_eq!(parsed[0].text, "a->b, \"c\"");
    assert_eq!(parsed[0].char_delay_ms, 20);
    assert_eq!(format_actions_to_dsl(&parsed), expr);

    // Validation bounds
    assert!(make_type_text("", 15, "").is_err());
    assert!(make_type_text(&"a".repeat(501), 15, "").is_err());
    assert!(make_type_text("bad\x07bell", 15, "").is_err());
    assert!(make_type_text("ok", 5_001, "").is_err());
    assert!(parse_quick_expression(r#"Type "unterminated"#).is_err());

    // Signed envelope roundtrip + timing estimate
    let mut profile = MacroProfile {
        name: "Type Text Test".to_string(),
        repeat_mode: RepeatMode::Count,
        repeat_count: 1,
        inter_cycle_delay_ms: 0,
        actions: vec![make_type_text("Hi!", 10, "Greet").unwrap()],
        ..Default::default()
    };
    assert_eq!(profile.total_cycle_wait_ms(), 30);
    let env = build_signed_envelope(&mut profile).unwrap();
    let bytes = serde_json::to_vec(&env).unwrap();
    let (loaded, verified) = parse_and_verify_envelope(&bytes, true).unwrap();
    assert!(verified);
    assert_eq!(loaded.actions[0].text, "Hi!");
    assert_eq!(loaded.actions[0].char_delay_ms, 10);

    // Legacy non-TypeText action JSON omits text/char_delay_ms fields
    let kp = make_key_press("E", 25, "").unwrap().to_json_value();
    assert!(kp.get("text").is_none());
    assert!(kp.get("char_delay_ms").is_none());

    // DryRunBackend emits type_char events
    let dry = Arc::new(DryRunBackend::default());
    let exec = MacroExecutor::new(Arc::clone(&dry) as _, 0.0, None);
    let telem = exec.run_blocking(profile).unwrap();
    assert_eq!(telem.state, ExecutorState::Idle);
    assert_eq!(telem.actions_executed, 1);
    let typed: Vec<String> = dry
        .events()
        .into_iter()
        .filter(|e| e.kind == "type_char")
        .map(|e| e.target)
        .collect();
    assert_eq!(typed, vec!["H", "i", "!"]);
}

#[test]
fn test_panic_abort_mid_hold_no_duplicate_key_up() {
    let dry = Arc::new(DryRunBackend::default());
    let exec = MacroExecutor::new(Arc::clone(&dry) as _, 1.0, None);
    let profile = MacroProfile {
        name: "Long Hold".to_string(),
        repeat_mode: RepeatMode::Count,
        repeat_count: 1,
        inter_cycle_delay_ms: 0,
        actions: vec![make_key_press("E", 5_000, "").unwrap()],
        ..Default::default()
    };
    exec.start(profile).unwrap();
    for _ in 0..50 {
        if dry.events().iter().any(|e| e.kind == "key_down") {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    exec.panic_abort(Duration::from_secs(2));
    let events = dry.events();
    let ups = events.iter().filter(|e| e.kind == "key_up").count();
    assert_eq!(ups, 1, "expected single key_up on panic abort, got {ups}");
    assert!(dry.held_keys().is_empty());
}

#[cfg(windows)]
#[test]
fn test_windows_native_com_shortcut_creation() {
    use ktap::installer::create_windows_shortcut;
    let tmp = TempDir::new().unwrap();
    let target = tmp.path().join("kTap.exe");
    let lnk = tmp.path().join("kTap.lnk");
    std::fs::write(&target, b"MZ-TEST").unwrap();
    assert!(create_windows_shortcut(&lnk, &target, "kTap Test Shortcut"));
    assert!(lnk.is_file());
    assert!(std::fs::metadata(&lnk).unwrap().len() > 0);
}

#[test]
#[ignore = "Requires live internet access to api.github.com"]
fn verify_live_tls_release_check() {
    match ktap::updater::fetch_latest_release(Some(VERSION), None, 15.0) {
        Ok(rel) => {
            println!("LIVE_TLS_OK version={} name={}", rel.version, rel.name);
        }
        Err(err) => {
            assert!(
                !err.message.contains("no TLS backend"),
                "TLS backend missing: {}",
                err.message
            );
            println!(
                "LIVE_TLS_HANDSHAKE_OK_NON200 reason={} status={:?} msg={}",
                err.reason, err.status_code, err.message
            );
            assert!(
                matches!(err.status_code, Some(403 | 429)),
                "Unexpected updater error: {}",
                err.message
            );
        }
    }
}
