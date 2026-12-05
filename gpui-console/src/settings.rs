use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const FPS_OPTIONS: [u32; 7] = [30, 60, 90, 120, 144, 165, 240];
pub const ASPECT_OPTIONS: [&str; 9] = [
    "auto", "16:9", "16:10", "21:9", "32:9", "4:3", "5:4", "3:2", "custom",
];
pub const POSE_PARTS: [(&str, &str); 6] = [
    ("head", "头部"),
    ("body", "身体"),
    ("leftArm", "左臂"),
    ("rightArm", "右臂"),
    ("leftLeg", "左腿"),
    ("rightLeg", "右腿"),
];

const BUNDLED_CAPES_JSON: &str = include_str!("../../native/assets/capes/catalog.json");

#[derive(Clone, Debug, Deserialize)]
pub struct CapeEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_zh: String,
}

impl CapeEntry {
    pub fn display_name(&self) -> String {
        if !self.name_zh.is_empty() && self.name_zh != self.name {
            format!("{} · {}", self.name_zh, self.name)
        } else if !self.name.is_empty() {
            self.name.clone()
        } else {
            self.id.clone()
        }
    }
}

pub fn load_cape_catalog() -> Vec<CapeEntry> {
    serde_json::from_str::<Vec<CapeEntry>>(BUNDLED_CAPES_JSON).unwrap_or_default()
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct CustomPose {
    pub head: [f32; 3],
    pub body: [f32; 3],
    pub left_arm: [f32; 3],
    pub right_arm: [f32; 3],
    pub left_leg: [f32; 3],
    pub right_leg: [f32; 3],
}

impl Default for CustomPose {
    fn default() -> Self {
        Self {
            head: [0.; 3],
            body: [0.; 3],
            left_arm: [0.; 3],
            right_arm: [0.; 3],
            left_leg: [0.; 3],
            right_leg: [0.; 3],
        }
    }
}

impl CustomPose {
    pub fn row(&self, idx: usize) -> [f32; 3] {
        match idx {
            0 => self.head,
            1 => self.body,
            2 => self.left_arm,
            3 => self.right_arm,
            4 => self.left_leg,
            _ => self.right_leg,
        }
    }
    pub fn row_mut(&mut self, idx: usize) -> &mut [f32; 3] {
        match idx {
            0 => &mut self.head,
            1 => &mut self.body,
            2 => &mut self.left_arm,
            3 => &mut self.right_arm,
            4 => &mut self.left_leg,
            _ => &mut self.right_leg,
        }
    }
    pub fn clean(&mut self) {
        for r in 0..6 {
            for v in self.row_mut(r).iter_mut() {
                *v = if v.is_finite() { v.clamp(-180., 180.) } else { 0. };
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct ConsoleSettings {
    pub posture: String,
    pub arm_model: String,
    pub typing_mode: String,
    pub typing_squash: f32,
    pub scale: f32,
    pub always_on_top: bool,
    pub lunar_fullscreen: bool,
    pub lunar_aspect: String,
    pub lunar_aspect_w: u32,
    pub lunar_aspect_h: u32,
    pub panel_bg_color: String,
    pub panel_bg_image: String,
    pub panel_bg_opacity: u32,
    pub click_through: bool,
    pub track_mouse: bool,
    pub keyboard_enabled: bool,
    pub keyboard_color: String,
    pub keyboard_style: String,
    pub hyp_quick_chat: bool,
    pub autostart: bool,
    pub show_cape: bool,
    pub cape_path: String,
    pub chibi: bool,
    pub da_blink: bool,
    pub da_dance: bool,
    pub wine: bool,
    pub decoration: String,
    pub cape_choice: String,
    pub typing_letters: bool,
    pub music_notes: bool,
    pub tease_enabled: bool,
    pub pat_enabled: bool,
    pub pat_volume: u32,
    pub lock_double_click: bool,
    #[serde(rename = "idleAnimation")]
    pub breathing_animation: bool,
    pub occasional_stretch: bool,
    pub occasional_tilt: bool,
    pub occasional_sleepy: bool,
    pub chibi_body_scale: f32,
    pub outer_layer: bool,
    pub fps: u32,
    pub skin_name: String,
    pub skin_path: String,
    pub detected_arm_model: Option<String>,
    pub head_sensitivity_x: f32,
    pub head_sensitivity_y: f32,
    pub head_range_x: f32,
    pub head_range_y: f32,
    pub head_center_x: f32,
    pub head_center_y: f32,
    pub model_rotation: [f32; 3],
    pub main_hand: String,
    pub custom_pose: CustomPose,
    pub custom_base: String,
    pub custom_sitting_pose: CustomPose,
}

impl Default for ConsoleSettings {
    fn default() -> Self {
        Self {
            posture: "sitting".into(),
            arm_model: "slim".into(),
            typing_mode: "precise".into(),
            typing_squash: 20.0,
            scale: 1.0,
            always_on_top: true,
            lunar_fullscreen: false,
            lunar_aspect: "auto".into(),
            lunar_aspect_w: 16,
            lunar_aspect_h: 9,
            panel_bg_color: "#FFFFFF".into(),
            panel_bg_image: String::new(),
            panel_bg_opacity: 35,
            click_through: true,
            track_mouse: true,
            keyboard_enabled: true,
            keyboard_color: "#83878A".into(),
            keyboard_style: "detailed".into(),
            hyp_quick_chat: false,
            autostart: false,
            show_cape: true,
            cape_path: String::new(),
            chibi: false,
            da_blink: true,
            da_dance: false,
            wine: false,
            decoration: "none".into(),
            cape_choice: "account".into(),
            typing_letters: false,
            music_notes: false,
            tease_enabled: false,
            pat_enabled: false,
            pat_volume: 40,
            lock_double_click: false,
            breathing_animation: false,
            occasional_stretch: false,
            occasional_tilt: false,
            occasional_sleepy: false,
            chibi_body_scale: 100.0,
            outer_layer: true,
            fps: 120,
            skin_name: "内置 · 林间旅人".into(),
            skin_path: String::new(),
            detected_arm_model: None,
            head_sensitivity_x: 100.0,
            head_sensitivity_y: 38.0,
            head_range_x: 85.0,
            head_range_y: 85.0,
            head_center_x: 0.0,
            head_center_y: 0.0,
            model_rotation: [0.0; 3],
            main_hand: "right".into(),
            custom_pose: CustomPose::default(),
            custom_base: "sitting".into(),
            custom_sitting_pose: CustomPose::default(),
        }
    }
}

impl ConsoleSettings {
    pub fn active_custom_pose(&self) -> &CustomPose {
        if self.custom_base == "sitting" {
            &self.custom_sitting_pose
        } else {
            &self.custom_pose
        }
    }
    pub fn active_custom_pose_mut(&mut self) -> &mut CustomPose {
        if self.custom_base == "sitting" {
            &mut self.custom_sitting_pose
        } else {
            &mut self.custom_pose
        }
    }
    pub fn clean(&mut self) {
        if !["standing", "sitting", "custom"].contains(&self.posture.as_str()) {
            self.posture = "standing".into();
        }
        if self.arm_model != "slim" {
            self.arm_model = "classic".into();
        }
        if self.typing_mode != "alternating" {
            self.typing_mode = "precise".into();
        }
        if !["simple", "detailed", "mechanical"].contains(&self.keyboard_style.as_str()) {
            self.keyboard_style = "simple".into();
        }
        self.keyboard_color = crate::theme::normalize_hex_color(&self.keyboard_color)
            .unwrap_or_else(|| "#83878A".into());
        self.panel_bg_color = crate::theme::normalize_hex_color(&self.panel_bg_color)
            .unwrap_or_else(|| "#FFFFFF".into());
        self.panel_bg_opacity = self.panel_bg_opacity.min(100);
        if !ASPECT_OPTIONS.contains(&self.lunar_aspect.as_str()) {
            self.lunar_aspect = "auto".into();
        }
        self.lunar_aspect_w = self.lunar_aspect_w.clamp(1, 1000);
        self.lunar_aspect_h = self.lunar_aspect_h.clamp(1, 1000);
        self.scale = self.scale.clamp(0.65, 1.8);
        self.typing_squash = self.typing_squash.clamp(0.0, 30.0);
        self.chibi_body_scale = self.chibi_body_scale.clamp(50.0, 180.0);
        self.pat_volume = self.pat_volume.min(100);
        self.fps = *FPS_OPTIONS
            .iter()
            .min_by_key(|&&f| f.abs_diff(self.fps))
            .unwrap_or(&120);
        self.head_sensitivity_x = self.head_sensitivity_x.clamp(0.0, 300.0);
        self.head_sensitivity_y = self.head_sensitivity_y.clamp(0.0, 300.0);
        self.head_range_x = self.head_range_x.clamp(0.0, 85.0);
        self.head_range_y = self.head_range_y.clamp(0.0, 85.0);
        self.head_center_x = self.head_center_x.clamp(-60.0, 60.0);
        self.head_center_y = self.head_center_y.clamp(-60.0, 60.0);
        if !["left", "right", "mapped", "reverse"].contains(&self.main_hand.as_str()) {
            self.main_hand = "right".into();
        }
        if !["none", "rabbit", "cat", "heart", "axolotl", "lollipop"]
            .contains(&self.decoration.as_str())
        {
            self.decoration = "none".into();
        }
        for v in &mut self.model_rotation {
            *v = if v.is_finite() { v.clamp(-180.0, 180.0) } else { 0.0 };
        }
        if self.custom_base != "sitting" {
            self.custom_base = "standing".into();
        }
        self.custom_pose.clean();
        self.custom_sitting_pose.clean();
    }
}

pub fn settings_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let p = PathBuf::from(appdata).join("minecraft-desktop-pet");
            if p.join("settings.json").is_file() || fs::create_dir_all(&p).is_ok() {
                return p;
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if !xdg.is_empty() {
                return PathBuf::from(xdg).join("minecraft-desktop-pet");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join(".config")
                .join("minecraft-desktop-pet");
        }
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("profile")))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn load_settings(dir: &Path) -> ConsoleSettings {
    let path = dir.join("settings.json");
    let mut s = fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str::<ConsoleSettings>(&raw).ok())
        .unwrap_or_default();
    s.clean();
    s
}

/// Lossless atomic merge-save: preserves unknown fields (like `position`) written by the pet process.
pub fn save_settings_merged(dir: &Path, settings: &ConsoleSettings) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("创建配置目录失败：{e}"))?;
    let path = dir.join("settings.json");
    let mut merged: Map<String, Value> = fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();

    let encoded = serde_json::to_value(settings)
        .map_err(|e| format!("序列化设置失败：{e}"))?;
    if let Some(obj) = encoded.as_object() {
        for (k, v) in obj {
            merged.insert(k.clone(), v.clone());
        }
    }

    let bytes = serde_json::to_vec_pretty(&Value::Object(merged))
        .map_err(|e| format!("格式化 JSON 失败：{e}"))?;
    atomic_write(&path, &bytes)?;
    notify_pet_reload();
    Ok(())
}

pub fn atomic_write(path: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let tmp = PathBuf::from(format!("{}.gpui.tmp", path.display()));
    let write_res = fs::File::create(&tmp).and_then(|mut f| {
        f.write_all(data)?;
        f.sync_all()
    });
    if write_res.is_ok() {
        if fs::rename(&tmp, path).is_ok() {
            return Ok(());
        }
        let _ = fs::remove_file(path);
        if fs::rename(&tmp, path).is_ok() {
            return Ok(());
        }
        let _ = fs::remove_file(&tmp);
    }
    fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}

/// Instant <5ms IPC notification to the running pet process on Windows.
pub fn notify_pet_reload() {
    #[cfg(target_os = "windows")]
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            FindWindowW, PostMessageW, WM_APP,
        };
        let class: Vec<u16> = "MinecraftDesktopPetNative\0".encode_utf16().collect();
        let hwnd = FindWindowW(class.as_ptr(), std::ptr::null());
        if !hwnd.is_null() {
            PostMessageW(hwnd, WM_APP + 15, 0, 0);
        }
    }
}

pub fn open_external_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

pub fn restart_pet() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let dir = exe.parent().unwrap_or_else(|| Path::new("."));
        let parent_dir = dir.parent().unwrap_or(dir);
        let candidates = [
            dir.join("Minecraft桌宠.exe"),
            dir.join("minecraft-pet.exe"),
            dir.join("minecraft-pet-custom.exe"),
            parent_dir.join("Minecraft桌宠.exe"),
            parent_dir.join("minecraft-pet.exe"),
            parent_dir.join("minecraft-pet-custom.exe"),
        ];
        for name in ["Minecraft桌宠.exe", "minecraft-pet.exe", "minecraft-pet-custom.exe"] {
            let _ = Command::new("taskkill").args(["/F", "/IM", name]).output();
        }
        std::thread::sleep(std::time::Duration::from_millis(350));
        if let Some(pet) = candidates.into_iter().find(|p| p.is_file()) {
            let cwd = pet.parent().unwrap_or(dir);
            Command::new(&pet)
                .current_dir(cwd)
                .spawn()
                .map_err(|e| format!("启动桌宠失败：{e}"))?;
            return Ok(());
        }
        Err("未找到同目录的桌宠主程序".into())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_capes_parse_cleanly() {
        let capes = load_cape_catalog();
        assert!(!capes.is_empty(), "bundled catalog.json should not be empty");
    }

    #[test]
    fn merge_save_preserves_pet_position_and_updates_fields() {
        let dir = std::env::temp_dir().join(format!(
            "mc-pet-gpui-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("settings.json"),
            r#"{"position":{"x":420.5,"y":280.0},"fps":60,"outerLayer":false}"#,
        )
        .unwrap();

        let mut s = load_settings(&dir);
        assert_eq!(s.fps, 60);
        assert!(!s.outer_layer);
        s.fps = 240;
        s.cape_choice = "15th_anniversary".into();
        s.lunar_fullscreen = true;
        save_settings_merged(&dir, &s).unwrap();

        let raw: Value =
            serde_json::from_str(&fs::read_to_string(dir.join("settings.json")).unwrap()).unwrap();
        assert_eq!(raw["position"]["x"], 420.5);
        assert_eq!(raw["fps"], 240);
        assert_eq!(raw["outerLayer"], false);
        assert_eq!(raw["capeChoice"], "15th_anniversary");
        assert_eq!(raw["lunarFullscreen"], true);
        let _ = fs::remove_dir_all(&dir);
    }
}
