//! Global hotkey listener with adaptive polling and instant Panic Kill-Switch detection.

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::engine::platform::{platform_get_async_key_state, platform_supports_key_polling};
use crate::models::keymap::{parse_key_combo, KeyInfo};

type HotkeyCallback = Arc<dyn Fn() + Send + Sync>;

struct BindingEntry {
    vks: Vec<u16>,
    keys: Vec<KeyInfo>,
    callback: HotkeyCallback,
    was_active: bool,
    pressed_now: bool,
}

struct HotkeyState {
    bindings: HashMap<String, BindingEntry>,
    stop_requested: bool,
    active_mode: bool,
    active_interval: Duration,
    idle_interval: Duration,
}

/// Monitors global key combinations (`start_stop`, `record`, `panic`) in the background.
pub struct GlobalHotkeyManager {
    state: Arc<Mutex<HotkeyState>>,
    stop_cv: Arc<Condvar>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Default for GlobalHotkeyManager {
    fn default() -> Self {
        Self::new(Duration::from_millis(20), Duration::from_millis(50))
    }
}

impl GlobalHotkeyManager {
    pub fn new(active_interval: Duration, idle_interval: Duration) -> Self {
        let active = active_interval.max(Duration::from_millis(5));
        let idle = idle_interval.max(active);
        Self {
            state: Arc::new(Mutex::new(HotkeyState {
                bindings: HashMap::new(),
                stop_requested: false,
                active_mode: false,
                active_interval: active,
                idle_interval: idle,
            })),
            stop_cv: Arc::new(Condvar::new()),
            thread: Mutex::new(None),
        }
    }

    pub fn current_poll_interval(&self) -> Duration {
        let st = self.state.lock().expect("hotkey lock");
        if st.active_mode {
            st.active_interval
        } else {
            st.idle_interval
        }
    }

    pub fn set_active_mode(&self, active: bool) {
        let mut st = self.state.lock().expect("hotkey lock");
        st.active_mode = active;
    }

    pub fn register<F>(&self, name: &str, combo: &str, callback: F) -> Result<(), String>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let keys = parse_key_combo(combo)?;
        let vks: Vec<u16> = keys.iter().map(|k| k.vk_code).collect();
        let mut st = self.state.lock().expect("hotkey lock");
        st.bindings.insert(
            name.to_string(),
            BindingEntry {
                vks,
                keys,
                callback: Arc::new(callback),
                was_active: false,
                pressed_now: false,
            },
        );
        Ok(())
    }

    pub fn unregister(&self, name: &str) {
        let mut st = self.state.lock().expect("hotkey lock");
        st.bindings.remove(name);
    }

    pub fn clear(&self) {
        let mut st = self.state.lock().expect("hotkey lock");
        st.bindings.clear();
    }

    pub fn registered_keys(&self, name: &str) -> Option<Vec<KeyInfo>> {
        self.state
            .lock()
            .expect("hotkey lock")
            .bindings
            .get(name)
            .map(|b| b.keys.clone())
    }

    pub fn start(&self) {
        if !platform_supports_key_polling() {
            return;
        }
        let mut guard = self.thread.lock().expect("hotkey thread");
        if guard.as_ref().is_some_and(|h| !h.is_finished()) {
            return;
        }
        if let Some(old) = guard.take() {
            let _ = old.join();
        }
        {
            let mut st = self.state.lock().expect("hotkey lock");
            st.stop_requested = false;
        }
        let state = Arc::clone(&self.state);
        let cv = Arc::clone(&self.stop_cv);
        if let Ok(handle) = std::thread::Builder::new()
            .name("kTap-Hotkeys".to_string())
            .spawn(move || Self::poll_loop(state, cv))
        {
            *guard = Some(handle);
        }
    }

    pub fn stop(&self) {
        {
            let mut st = self.state.lock().expect("hotkey lock");
            st.stop_requested = true;
            self.stop_cv.notify_all();
        }
        let handle = self.thread.lock().expect("hotkey thread").take();
        if let Some(h) = handle {
            let _ = h.join();
        }
    }

    pub fn trigger_for_test(&self, name: &str) -> bool {
        let cb = {
            let st = self.state.lock().expect("hotkey lock");
            st.bindings.get(name).map(|b| Arc::clone(&b.callback))
        };
        if let Some(callback) = cb {
            callback();
            true
        } else {
            false
        }
    }

    fn modifier_vk_family(vk: u16) -> &'static [u16] {
        match vk {
            0x11 => &[0x11, 0xA2, 0xA3], // Ctrl
            0x10 => &[0x10, 0xA0, 0xA1], // Shift
            0x12 => &[0x12, 0xA4, 0xA5], // Alt
            0x5B => &[0x5B, 0x5C],       // Win / Super
            _ => &[],
        }
    }

    fn is_combo_vk_pressed_with<F>(vk: u16, is_modifier: bool, is_pressed: &mut F) -> bool
    where
        F: FnMut(u16) -> bool,
    {
        if is_modifier {
            let fam = Self::modifier_vk_family(vk);
            if !fam.is_empty() {
                return fam.iter().any(|&v| is_pressed(v));
            }
        }
        is_pressed(vk)
    }

    /// Evaluate a single key-state poll snapshot and invoke matching callbacks.
    /// Multi-key chords suppress shorter bindings sharing the same primary key
    /// (except `"panic"`, which always fires unconditionally).
    pub fn poll_once_with<F>(&self, is_pressed: F) -> usize
    where
        F: FnMut(u16) -> bool,
    {
        Self::poll_state_with(&self.state, is_pressed)
    }

    fn poll_state_with<F>(state: &Arc<Mutex<HotkeyState>>, mut is_pressed: F) -> usize
    where
        F: FnMut(u16) -> bool,
    {
        let callbacks_to_fire: Vec<HotkeyCallback> = {
            let mut st = state.lock().expect("hotkey lock");
            let mut max_stack: [(u16, usize); 8] = [(0, 0); 8];
            let mut max_stack_len = 0usize;
            let mut max_overflow: Vec<(u16, usize)> = Vec::new();
            let mut pressed_any = false;

            for entry in st.bindings.values_mut() {
                if entry.vks.is_empty() {
                    entry.pressed_now = false;
                    continue;
                }
                let primary_vk = entry.vks[entry.vks.len() - 1];
                let mut all_pressed = is_pressed(primary_vk);
                if all_pressed && entry.vks.len() > 1 {
                    for &mod_vk in &entry.vks[..entry.vks.len() - 1] {
                        if !Self::is_combo_vk_pressed_with(mod_vk, true, &mut is_pressed) {
                            all_pressed = false;
                            break;
                        }
                    }
                }
                entry.pressed_now = all_pressed;
                if all_pressed {
                    pressed_any = true;
                    let len = entry.vks.len();
                    if let Some((_, cur)) = max_stack[..max_stack_len]
                        .iter_mut()
                        .find(|(vk, _)| *vk == primary_vk)
                    {
                        *cur = (*cur).max(len);
                    } else if max_stack_len < max_stack.len() {
                        max_stack[max_stack_len] = (primary_vk, len);
                        max_stack_len += 1;
                    } else if let Some((_, cur)) =
                        max_overflow.iter_mut().find(|(vk, _)| *vk == primary_vk)
                    {
                        *cur = (*cur).max(len);
                    } else {
                        max_overflow.push((primary_vk, len));
                    }
                } else {
                    entry.was_active = false;
                }
            }

            if !pressed_any {
                return 0;
            }

            let mut to_fire = Vec::new();
            for (name, entry) in st.bindings.iter_mut() {
                if !entry.pressed_now {
                    continue;
                }
                let primary_vk = entry.vks[entry.vks.len() - 1];
                let max_len = max_stack[..max_stack_len]
                    .iter()
                    .find(|(vk, _)| *vk == primary_vk)
                    .or_else(|| max_overflow.iter().find(|(vk, _)| *vk == primary_vk))
                    .map(|&(_, len)| len)
                    .unwrap_or(1);
                let suppressed = name != "panic" && max_len > 1 && entry.vks.len() < max_len;
                if !entry.was_active {
                    entry.was_active = true;
                    if !suppressed {
                        to_fire.push(Arc::clone(&entry.callback));
                    }
                }
            }
            to_fire
        };

        let count = callbacks_to_fire.len();
        for cb in callbacks_to_fire {
            cb();
        }
        count
    }

    fn poll_loop(state: Arc<Mutex<HotkeyState>>, cv: Arc<Condvar>) {
        loop {
            {
                let mut st = state.lock().expect("hotkey lock");
                if st.stop_requested {
                    break;
                }
                let wait = if st.active_mode {
                    st.active_interval
                } else {
                    st.idle_interval
                };
                let (guard, _) = cv.wait_timeout(st, wait).expect("hotkey cv wait");
                st = guard;
                if st.stop_requested {
                    break;
                }
                if st.bindings.is_empty() {
                    continue;
                }
            }

            let _ = Self::poll_state_with(&state, platform_get_async_key_state);
        }
    }
}

impl Drop for GlobalHotkeyManager {
    fn drop(&mut self) {
        self.stop();
    }
}
