use crate::orbs::OrbState;
use crate::renderer::{Palette, ShapeMode};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const STALE_MS: u64 = 180_000;

fn home_dir() -> PathBuf {
    env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn plugin_state_dir() -> PathBuf {
    home_dir()
        .join(".gemini")
        .join("config")
        .join("plugins")
        .join("thinking-orbs")
        .join(".state")
}

pub fn state_file_path() -> PathBuf {
    plugin_state_dir().join("state.json")
}

pub fn config_file_path() -> PathBuf {
    plugin_state_dir().join("desktop-config.json")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopConfig {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub size: i32,
    pub shape: ShapeMode,
    pub palette: Palette,
    pub always_on_top: bool,
    pub locked: bool,
    pub click_through: bool,
    pub speed: f64,
}

impl Default for DesktopConfig {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            size: 116,
            shape: ShapeMode::Circle,
            palette: Palette::Rainbow,
            always_on_top: true,
            locked: false,
            click_through: false,
            speed: 1.0,
        }
    }
}

impl DesktopConfig {
    pub fn load() -> Self {
        Self::load_from(&config_file_path())
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut cfg: Self = serde_json::from_str(&raw).unwrap_or_default();
        if ![72, 96, 116, 152].contains(&cfg.size) {
            cfg.size = 116;
        }
        if !cfg.speed.is_finite() || cfg.speed <= 0.1 || cfg.speed > 4.0 {
            cfg.speed = 1.0;
        }
        cfg
    }

    pub fn save(&self) {
        self.save_to(&config_file_path());
    }

    pub fn save_to(&self, path: &Path) {
        let Some(parent) = path.parent() else {
            return;
        };
        let _ = fs::create_dir_all(parent);
        let Ok(json) = serde_json::to_string_pretty(self) else {
            return;
        };
        let tmp = parent.join(format!("desktop-config.{}.tmp", std::process::id()));
        if fs::write(&tmp, &json).is_ok() {
            if fs::rename(&tmp, path).is_err() {
                let _ = fs::write(path, &json);
                let _ = fs::remove_file(&tmp);
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct LiveState {
    pub state: OrbState,
    pub is_error: bool,
    pub label: String,
    pub detail: String,
    pub tool_name: Option<String>,
    pub updated_at_ms: u64,
    pub has_events: bool,
}

impl Default for LiveState {
    fn default() -> Self {
        Self {
            state: OrbState::Breathing,
            is_error: false,
            label: "Pronto".to_string(),
            detail: String::new(),
            tool_name: None,
            updated_at_ms: 0,
            has_events: false,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawStateJson {
    state: Option<String>,
    is_error: Option<bool>,
    label: Option<String>,
    detail: Option<String>,
    tool_name: Option<String>,
    event: Option<String>,
    updated_at: Option<u64>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub struct StateWatcher {
    path: PathBuf,
    last_mtime: Option<SystemTime>,
    last_check: Instant,
    last_stale_check: Instant,
    pub current: LiveState,
}

impl StateWatcher {
    pub fn new() -> Self {
        Self::with_path(state_file_path())
    }

    pub fn with_path(path: PathBuf) -> Self {
        let mut w = Self {
            path,
            last_mtime: None,
            last_check: Instant::now() - Duration::from_secs(10),
            last_stale_check: Instant::now() - Duration::from_secs(10),
            current: LiveState::default(),
        };
        let _ = w.poll_force();
        w
    }

    /// Returns true if `current` changed.
    pub fn poll(&mut self) -> bool {
        let now = Instant::now();
        if now.duration_since(self.last_check) < Duration::from_millis(120) {
            return false;
        }
        self.last_check = now;

        let mtime = fs::metadata(&self.path).and_then(|m| m.modified()).ok();
        let file_changed = mtime.is_some() && mtime != self.last_mtime;
        let check_stale = now.duration_since(self.last_stale_check) >= Duration::from_secs(5);

        if file_changed {
            self.last_mtime = mtime;
            self.last_stale_check = now;
            return self.read_and_update();
        }

        if check_stale {
            self.last_stale_check = now;
            if self.current.has_events
                && self.current.state != OrbState::Breathing
                && self.current.updated_at_ms > 0
                && now_ms().saturating_sub(self.current.updated_at_ms) > STALE_MS
            {
                self.current.state = OrbState::Breathing;
                self.current.is_error = false;
                self.current.label = "Pronto".to_string();
                self.current.tool_name = None;
                self.current.detail.clear();
                return true;
            }
        }

        false
    }

    fn poll_force(&mut self) -> bool {
        self.last_mtime = fs::metadata(&self.path).and_then(|m| m.modified()).ok();
        self.read_and_update()
    }

    fn read_and_update(&mut self) -> bool {
        let Ok(raw) = fs::read_to_string(&self.path) else {
            return false;
        };
        let Ok(parsed) = serde_json::from_str::<RawStateJson>(&raw) else {
            return false;
        };

        let updated_at_ms = parsed.updated_at.unwrap_or_else(now_ms);
        let stale = updated_at_ms > 0 && now_ms().saturating_sub(updated_at_ms) > STALE_MS;
        let raw_state = parsed
            .state
            .as_deref()
            .and_then(OrbState::from_str_name)
            .unwrap_or(OrbState::Breathing);

        let (state, is_error, label, detail, tool_name) = if stale && raw_state != OrbState::Breathing {
            (
                OrbState::Breathing,
                false,
                "Pronto".to_string(),
                String::new(),
                None,
            )
        } else {
            (
                raw_state,
                parsed.is_error.unwrap_or(false),
                parsed
                    .label
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| raw_state.pt_label().to_string()),
                parsed.detail.unwrap_or_default(),
                parsed.tool_name.filter(|s| !s.trim().is_empty()),
            )
        };

        let next = LiveState {
            state,
            is_error,
            label,
            detail,
            tool_name,
            updated_at_ms,
            has_events: parsed.event.is_some(),
        };

        let changed = next.state != self.current.state
            || next.is_error != self.current.is_error
            || next.label != self.current.label
            || next.detail != self.current.detail
            || next.tool_name != self.current.tool_name;
        self.current = next;
        changed
    }

    pub fn tooltip_text(&self) -> String {
        let base = if self.current.has_events {
            if let Some(ref tool) = self.current.tool_name {
                format!("Thinking Orbs — {} ({})", self.current.label, tool)
            } else {
                format!("Thinking Orbs — {}", self.current.label)
            }
        } else {
            "Thinking Orbs — Aguardando Antigravity".to_string()
        };
        truncate_chars(&base, 120)
    }
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_roundtrip() {
        let dir = env::temp_dir().join(format!("thinking_orbs_test_{}", std::process::id()));
        let path = dir.join("desktop-config.json");
        let cfg = DesktopConfig {
            x: Some(320),
            y: Some(240),
            size: 96,
            shape: ShapeMode::Horizontal,
            palette: Palette::Transparent,
            always_on_top: false,
            locked: true,
            click_through: false,
            speed: 1.5,
        };
        cfg.save_to(&path);
        let loaded = DesktopConfig::load_from(&path);
        assert_eq!(loaded.x, Some(320));
        assert_eq!(loaded.y, Some(240));
        assert_eq!(loaded.size, 96);
        assert_eq!(loaded.shape, ShapeMode::Horizontal);
        assert_eq!(loaded.palette, Palette::Transparent);
        assert!(!loaded.always_on_top);
        assert!(loaded.locked);
        assert!((loaded.speed - 1.5).abs() < 1e-6);
        let _ = fs::remove_dir_all(&dir);
    }
}
