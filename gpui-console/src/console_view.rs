use crate::online::{self, FetchedSkin};
use crate::settings::{
    self, CapeEntry, ConsoleSettings, ASPECT_OPTIONS, FPS_OPTIONS, POSE_PARTS,
};
use crate::theme::{self, hex, hex_alpha};
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    General,
    Pose,
    Vision,
    Game,
    Style,
}

impl Page {
    const ALL: [Page; 5] = [
        Page::General,
        Page::Pose,
        Page::Vision,
        Page::Game,
        Page::Style,
    ];
    fn icon(self) -> &'static str {
        match self {
            Page::General => "◈",
            Page::Pose => "❖",
            Page::Vision => "◎",
            Page::Game => "⬡",
            Page::Style => "◐",
        }
    }
    fn label_cn(self) -> &'static str {
        match self {
            Page::General => "常规",
            Page::Pose => "姿态",
            Page::Vision => "视线",
            Page::Game => "游戏",
            Page::Style => "外观",
        }
    }
    fn title_cn(self) -> &'static str {
        match self {
            Page::General => "常规设置",
            Page::Pose => "自定义姿态",
            Page::Vision => "视线与键盘",
            Page::Game => "游戏与披风",
            Page::Style => "键盘与外观",
        }
    }
    fn title_en(self) -> &'static str {
        match self {
            Page::General => "General",
            Page::Pose => "Pose",
            Page::Vision => "Vision",
            Page::Game => "Game",
            Page::Style => "Style",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActiveField {
    None,
    OnlineId,
    KeyboardColor,
    PanelBgColor,
    AspectW,
    AspectH,
}

pub struct ConsoleView {
    profile_dir: PathBuf,
    settings: ConsoleSettings,
    capes: Vec<CapeEntry>,
    page: Page,
    status: String,
    fetching_skin: bool,
    active_field: ActiveField,
    online_id_input: String,
    kb_color_input: String,
    bg_color_input: String,
    aspect_w_input: String,
    aspect_h_input: String,
    cape_dropdown_open: bool,
    aspect_dropdown_open: bool,
    focus_handle: FocusHandle,
}

impl ConsoleView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let profile_dir = settings::settings_dir();
        let settings = settings::load_settings(&profile_dir);
        let capes = settings::load_cape_catalog();
        let kb_color_input = settings.keyboard_color.clone();
        let bg_color_input = settings.panel_bg_color.clone();
        let aspect_w_input = settings.lunar_aspect_w.to_string();
        let aspect_h_input = settings.lunar_aspect_h.to_string();
        Self {
            profile_dir,
            settings,
            capes,
            page: Page::General,
            status: "已实时同步".into(),
            fetching_skin: false,
            active_field: ActiveField::None,
            online_id_input: String::new(),
            kb_color_input,
            bg_color_input,
            aspect_w_input,
            aspect_h_input,
            cape_dropdown_open: false,
            aspect_dropdown_open: false,
            focus_handle: cx.focus_handle(),
        }
    }

    fn persist(&mut self, msg: &str, cx: &mut Context<Self>) {
        self.settings.clean();
        match settings::save_settings_merged(&self.profile_dir, &self.settings) {
            Ok(()) => self.status = msg.to_string(),
            Err(e) => self.status = format!("保存失败：{e}"),
        }
        cx.notify();
    }

    fn mutate<F: FnOnce(&mut ConsoleSettings)>(
        &mut self,
        f: F,
        msg: &str,
        cx: &mut Context<Self>,
    ) {
        f(&mut self.settings);
        self.persist(msg, cx);
    }

    fn active_buffer_mut(&mut self) -> Option<&mut String> {
        match self.active_field {
            ActiveField::None => None,
            ActiveField::OnlineId => Some(&mut self.online_id_input),
            ActiveField::KeyboardColor => Some(&mut self.kb_color_input),
            ActiveField::PanelBgColor => Some(&mut self.bg_color_input),
            ActiveField::AspectW => Some(&mut self.aspect_w_input),
            ActiveField::AspectH => Some(&mut self.aspect_h_input),
        }
    }

    fn commit_active_field(&mut self, cx: &mut Context<Self>) {
        match self.active_field {
            ActiveField::OnlineId => self.start_fetch_skin(cx),
            ActiveField::KeyboardColor => {
                if let Some(norm) = theme::normalize_hex_color(&self.kb_color_input) {
                    self.kb_color_input = norm.clone();
                    self.mutate(|s| s.keyboard_color = norm, "键盘色号已应用", cx);
                } else {
                    self.status = "请输入六位十六进制色号，例如 #83878A".into();
                    cx.notify();
                }
            }
            ActiveField::PanelBgColor => {
                if let Some(norm) = theme::normalize_hex_color(&self.bg_color_input) {
                    self.bg_color_input = norm.clone();
                    self.mutate(|s| s.panel_bg_color = norm, "控制台底色已更新", cx);
                } else {
                    self.status = "请输入六位十六进制色号，例如 #FFFFFF".into();
                    cx.notify();
                }
            }
            ActiveField::AspectW | ActiveField::AspectH => {
                let w = self.aspect_w_input.trim().parse::<u32>().unwrap_or(16).clamp(1, 1000);
                let h = self.aspect_h_input.trim().parse::<u32>().unwrap_or(9).clamp(1, 1000);
                self.aspect_w_input = w.to_string();
                self.aspect_h_input = h.to_string();
                self.mutate(
                    |s| {
                        s.lunar_aspect_w = w;
                        s.lunar_aspect_h = h;
                        s.lunar_aspect = "custom".into();
                    },
                    "自定义屏幕比例已应用",
                    cx,
                );
            }
            ActiveField::None => {}
        }
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_field == ActiveField::None {
            return;
        }
        let ks = &event.keystroke;
        if ks.key == "escape" {
            self.active_field = ActiveField::None;
            cx.notify();
            return;
        }
        if ks.key == "enter" {
            self.commit_active_field(cx);
            return;
        }
        if ks.key == "backspace" {
            if let Some(buf) = self.active_buffer_mut() {
                buf.pop();
            }
            cx.notify();
            return;
        }
        if (ks.modifiers.control || ks.modifiers.platform) && ks.key.eq_ignore_ascii_case("v") {
            if let Some(item) = cx.read_from_clipboard() {
                if let Some(text) = item.text() {
                    let clean: String = text.chars().filter(|c| !c.is_control()).collect();
                    let field = self.active_field;
                    if let Some(buf) = self.active_buffer_mut() {
                        buf.push_str(&clean);
                        let max_len = match field {
                            ActiveField::OnlineId => 36,
                            ActiveField::KeyboardColor | ActiveField::PanelBgColor => 7,
                            ActiveField::AspectW | ActiveField::AspectH => 4,
                            ActiveField::None => 0,
                        };
                        if buf.len() > max_len {
                            buf.truncate(max_len);
                        }
                    }
                    cx.notify();
                }
            }
            return;
        }
        if !ks.modifiers.control && !ks.modifiers.platform && !ks.modifiers.alt {
            if let Some(ch) = ks.key_char.as_deref() {
                let field = self.active_field;
                if let Some(buf) = self.active_buffer_mut() {
                    for c in ch.chars().filter(|c| !c.is_control()) {
                        let allowed = match field {
                            ActiveField::OnlineId => {
                                (c.is_ascii_alphanumeric() || c == '_' || c == '-')
                                    && buf.len() < 36
                            }
                            ActiveField::KeyboardColor | ActiveField::PanelBgColor => {
                                (c.is_ascii_hexdigit() || c == '#') && buf.len() < 7
                            }
                            ActiveField::AspectW | ActiveField::AspectH => {
                                c.is_ascii_digit() && buf.len() < 4
                            }
                            ActiveField::None => false,
                        };
                        if allowed {
                            buf.push(c);
                        }
                    }
                }
                cx.notify();
            }
        }
    }

    fn start_fetch_skin(&mut self, cx: &mut Context<Self>) {
        if self.fetching_skin {
            return;
        }
        let id = self.online_id_input.trim().to_string();
        if let Err(e) = online::validate_identity(&id) {
            self.status = e;
            cx.notify();
            return;
        }
        self.fetching_skin = true;
        self.status = "正在连接 Mojang 获取正版皮肤…".into();
        let profile_dir = self.profile_dir.clone();
        cx.notify();

        let task = cx
            .background_executor()
            .spawn(async move { online::fetch_mojang_skin(&id, &profile_dir) });

        cx.spawn(async move |this, cx| {
            let result: Result<FetchedSkin, String> = task.await;
            let _ = this.update(cx, |view, cx| {
                view.fetching_skin = false;
                match result {
                    Ok(fetched) => {
                        let name = fetched.name.clone();
                        let has_cape = !fetched.cape_path.is_empty();
                        view.settings.skin_path = fetched.skin_path;
                        view.settings.skin_name = format!("{name} · 正版皮肤");
                        view.settings.arm_model = fetched.arm_model.clone();
                        view.settings.detected_arm_model = Some(fetched.arm_model);
                        if has_cape {
                            view.settings.cape_path = fetched.cape_path;
                            view.settings.cape_choice = "account".into();
                            view.settings.show_cape = true;
                        } else {
                            view.settings.cape_path.clear();
                        }
                        let note = format!(
                            "已获取 {name} 的正版皮肤{}{}",
                            if has_cape { "与披风" } else { "" },
                            if fetched.legacy { "（旧版 64×32）" } else { "" }
                        );
                        view.persist(&note, cx);
                    }
                    Err(e) => {
                        view.status = e;
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    fn pick_local_skin(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择 Minecraft PNG 皮肤".into()),
        });
        let profile_dir = self.profile_dir.clone();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return; };
            let Some(src) = paths.into_iter().next() else { return; };
            let res: Result<(String, String), String> = (|| {
                let bytes = std::fs::read(&src).map_err(|e| format!("读取皮肤失败：{e}"))?;
                image::load_from_memory(&bytes)
                    .map_err(|e| format!("皮肤 PNG 格式无效：{e}"))?;
                let dest = profile_dir.join("skin.png");
                settings::atomic_write(&dest, &bytes)?;
                let name = src
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("导入皮肤")
                    .to_string();
                Ok((dest.to_string_lossy().into_owned(), format!("{name} · 导入皮肤")))
            })();
            let _ = this.update(cx, |view, cx| match res {
                Ok((path, name)) => {
                    view.settings.skin_path = path;
                    view.settings.skin_name = name;
                    view.persist("本地皮肤已导入并同步", cx);
                }
                Err(e) => {
                    view.status = e;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn pick_bg_image(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择控制台背景图片（PNG / JPG）".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return; };
            let Some(src) = paths.into_iter().next() else { return; };
            let path = src.to_string_lossy().into_owned();
            let _ = this.update(cx, |view, cx| {
                view.settings.panel_bg_image = path;
                view.settings.panel_bg_opacity = view.settings.panel_bg_opacity.max(15);
                view.persist("背景图片已更新", cx);
            });
        })
        .detach();
    }

    fn cape_display_label(&self) -> String {
        match self.settings.cape_choice.as_str() {
            "account" => "跟随正版账号".into(),
            "none" => "无披风".into(),
            id => self
                .capes
                .iter()
                .find(|c| c.id == id)
                .map(|c| c.display_name())
                .unwrap_or_else(|| id.to_string()),
        }
    }

    fn aspect_display_label(&self) -> &'static str {
        match self.settings.lunar_aspect.as_str() {
            "auto" => "自动（跟随游戏所在显示器）",
            "16:9" => "16:9",
            "16:10" => "16:10",
            "21:9" => "21:9",
            "32:9" => "32:9",
            "4:3" => "4:3",
            "5:4" => "5:4",
            "3:2" => "3:2",
            "custom" => "自定义比例",
            _ => "自动（跟随游戏所在显示器）",
        }
    }

    // ---------- Reusable GitHub Light Primer UI Building Blocks ----------

    fn render_card(
        &self,
        title: &str,
        subtitle: Option<&str>,
        children: Vec<AnyElement>,
    ) -> Div {
        let mut header = div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(16.0))
            .py(px(9.0))
            .bg(hex(theme::SUBTLE_BG))
            .border_b_1()
            .border_color(hex(theme::BORDER))
            .child(
                div()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(hex(theme::TEXT))
                    .child(title.to_string()),
            );
        if let Some(sub) = subtitle {
            header = header.child(
                div()
                    .text_size(px(11.0))
                    .text_color(hex(theme::MUTED))
                    .child(sub.to_string()),
            );
        }

        let mut body = div().flex().flex_col().px(px(16.0)).py(px(4.0));
        for (idx, child) in children.into_iter().enumerate() {
            let row_wrap = if idx > 0 {
                div().border_t_1().border_color(hex(theme::BORDER_MUTED)).child(child)
            } else {
                div().child(child)
            };
            body = body.child(row_wrap);
        }

        div()
            .flex()
            .flex_col()
            .bg(hex(theme::CANVAS))
            .border_1()
            .border_color(hex(theme::BORDER))
            .rounded(px(theme::RADIUS_CARD))
            .overflow_hidden()
            .child(header)
            .child(body)
    }

    fn render_row(&self, label: &str, hint: Option<&str>, right: AnyElement) -> AnyElement {
        let mut middle = div().flex_1().min_w_0();
        if let Some(h) = hint {
            middle = middle.child(
                div()
                    .text_size(px(11.0))
                    .text_color(hex(theme::MUTED))
                    .child(h.to_string()),
            );
        }
        div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .py(px(7.0))
            .min_h(px(36.0))
            .child(
                div()
                    .w(px(108.0))
                    .flex_none()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(hex(theme::TEXT))
                    .child(label.to_string()),
            )
            .child(middle)
            .child(right)
            .into_any_element()
    }

    fn render_switch(
        &self,
        id: &'static str,
        checked: bool,
        on_click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let bg = if checked { theme::ACCENT } else { theme::SWITCH_OFF };
        let border = if checked { theme::ACCENT_DARK } else { theme::BORDER };
        let knob_left = if checked { 20.0 } else { 2.0 };
        let knob_border = if checked { theme::ACCENT } else { theme::SWITCH_KNOB_BORDER };

        div()
            .id(id)
            .relative()
            .w(px(38.0))
            .h(px(20.0))
            .rounded(px(10.0))
            .bg(hex(bg))
            .border_1()
            .border_color(hex(border))
            .cursor_pointer()
            .flex_none()
            .on_click(cx.listener(move |this, _ev, _win, cx| on_click(this, cx)))
            .child(
                div()
                    .absolute()
                    .top(px(2.0))
                    .left(px(knob_left))
                    .w(px(14.0))
                    .h(px(14.0))
                    .rounded(px(7.0))
                    .bg(hex(theme::WHITE))
                    .border_1()
                    .border_color(hex(knob_border)),
            )
            .into_any_element()
    }

    fn render_button(
        &self,
        id: &'static str,
        label: &str,
        primary: bool,
        small: bool,
        on_click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (bg, hover_bg, border, fg) = if primary {
            (theme::GREEN, theme::GREEN_HOVER, theme::GREEN_HOVER, theme::WHITE)
        } else {
            (theme::SUBTLE_BG, theme::HOVER_BG, theme::BORDER, theme::TEXT)
        };
        let (h, px_pad, font_sz, rad) = if small {
            (28.0, 10.0, 11.5, 5.0)
        } else {
            (32.0, 13.0, 12.0, theme::RADIUS_CARD)
        };

        div()
            .id(id)
            .h(px(h))
            .px(px(px_pad))
            .rounded(px(rad))
            .bg(hex(bg))
            .hover(move |s| s.bg(hex(hover_bg)))
            .border_1()
            .border_color(hex(border))
            .text_size(px(font_sz))
            .font_weight(if primary {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .text_color(hex(fg))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .flex_none()
            .on_click(cx.listener(move |this, _ev, _win, cx| on_click(this, cx)))
            .child(label.to_string())
            .into_any_element()
    }

    fn render_segmented(
        &self,
        id_prefix: &'static str,
        options: &[(&'static str, &'static str)],
        selected: &str,
        on_select: impl Fn(&mut Self, &'static str, &mut Context<Self>) + Clone + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut wrap = div()
            .flex()
            .items_center()
            .gap(px(2.0))
            .p(px(2.0))
            .bg(hex(theme::SUBTLE_BG))
            .border_1()
            .border_color(hex(theme::BORDER))
            .rounded(px(theme::RADIUS_CARD));

        for (i, &(val, label)) in options.iter().enumerate() {
            let active = val == selected;
            let cb = on_select.clone();
            let item = div()
                .id((id_prefix, i))
                .px(px(10.0))
                .py(px(4.0))
                .rounded(px(theme::RADIUS_INNER))
                .text_size(px(12.0))
                .cursor_pointer()
                .when(active, |d| {
                    d.bg(hex(theme::CANVAS))
                        .border_1()
                        .border_color(hex(theme::BORDER))
                        .text_color(hex(theme::TEXT))
                        .font_weight(FontWeight::SEMIBOLD)
                })
                .when(!active, |d| {
                    d.border_1()
                        .border_color(hex_alpha(theme::SUBTLE_BG, 0.0))
                        .text_color(hex(theme::MUTED))
                        .hover(|s| s.text_color(hex(theme::TEXT)))
                })
                .on_click(cx.listener(move |this, _ev, _win, cx| cb(this, val, cx)))
                .child(label);
            wrap = wrap.child(item);
        }
        wrap.into_any_element()
    }

    fn render_text_input(
        &self,
        id: &'static str,
        field: ActiveField,
        value: &str,
        placeholder: &str,
        width: Option<f32>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focused = self.active_field == field;
        let display = if value.is_empty() && !focused {
            placeholder.to_string()
        } else if focused {
            format!("{value}|")
        } else {
            value.to_string()
        };
        let color = if value.is_empty() && !focused {
            theme::SUBTLE_TEXT
        } else {
            theme::TEXT
        };

        let mut d = div()
            .id(id)
            .h(px(32.0))
            .px(px(10.0))
            .rounded(px(theme::RADIUS_CARD))
            .bg(hex(if focused { theme::CANVAS } else { theme::SUBTLE_BG }))
            .border_1()
            .border_color(hex(if focused { theme::ACCENT } else { theme::BORDER }))
            .flex()
            .items_center()
            .text_size(px(12.0))
            .text_color(hex(color))
            .cursor_text()
            .overflow_hidden()
            .on_click(cx.listener(move |this, _ev, window, cx| {
                this.active_field = field;
                window.focus(&this.focus_handle);
                cx.notify();
            }))
            .child(display);
        if let Some(w) = width {
            d = d.w(px(w)).flex_none();
        } else {
            d = d.flex_1().min_w_0();
        }
        d.into_any_element()
    }

    /// Precision GitHub-Light slider with clickable steppers (`−` / `+`, Shift for 5×) and visual track.
    #[allow(clippy::too_many_arguments)]
    fn render_stepper_slider(
        &self,
        id_prefix: &'static str,
        value: f32,
        min: f32,
        max: f32,
        step: f32,
        track_w: f32,
        display: String,
        on_change: impl Fn(&mut Self, f32, &mut Context<Self>) + Clone + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ratio = ((value - min) / (max - min).max(1e-5)).clamp(0.0, 1.0);
        let fill_w = (track_w * ratio).round();
        let thumb_x = (fill_w - 6.0).clamp(0.0, (track_w - 12.0).max(0.0));
        let cb_dec = on_change.clone();
        let cb_inc = on_change.clone();
        let cb_mid = on_change;

        let step_btn = |suffix: usize, sym: &'static str, dir: f32, cb: Box<dyn Fn(&mut Self, f32, &mut Context<Self>)>| {
            div()
                .id((id_prefix, suffix))
                .w(px(21.0))
                .h(px(21.0))
                .rounded(px(theme::RADIUS_INNER))
                .bg(hex(theme::SUBTLE_BG))
                .hover(|s| s.bg(hex(theme::HOVER_BG)))
                .border_1()
                .border_color(hex(theme::BORDER))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.0))
                .text_color(hex(theme::TEXT_2))
                .cursor_pointer()
                .flex_none()
                .on_click(cx.listener(move |this, ev: &ClickEvent, _win, cx| {
                    let mult = if ev.modifiers().shift { 5.0 } else { 1.0 };
                    let next = (value + dir * step * mult).clamp(min, max);
                    cb(this, next, cx);
                }))
                .child(sym)
        };

        // 10 clickable segments across the bar for instant direct seek
        let mut bar_segments = div()
            .absolute()
            .inset_0()
            .flex()
            .items_center();
        for seg in 0..10usize {
            let cb_seg = cb_mid.clone();
            let target = min + (max - min) * (seg as f32 / 9.0);
            bar_segments = bar_segments.child(
                div()
                    .id((id_prefix, 100 + seg))
                    .flex_1()
                    .h_full()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                        let snapped = (target / step).round() * step;
                        cb_seg(this, snapped.clamp(min, max), cx);
                    })),
            );
        }

        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(step_btn(1, "−", -1.0, Box::new(cb_dec)))
            .child(
                div()
                    .relative()
                    .w(px(track_w))
                    .h(px(16.0))
                    .flex()
                    .items_center()
                    .flex_none()
                    .child(
                        div()
                            .w_full()
                            .h(px(4.0))
                            .rounded(px(2.0))
                            .bg(hex(theme::TRACK_BG))
                            .child(
                                div()
                                    .w(px(fill_w))
                                    .h_full()
                                    .rounded(px(2.0))
                                    .bg(hex(theme::ACCENT)),
                            ),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(2.0))
                            .left(px(thumb_x))
                            .w(px(12.0))
                            .h(px(12.0))
                            .rounded(px(6.0))
                            .bg(hex(theme::WHITE))
                            .border_2()
                            .border_color(hex(theme::ACCENT)),
                    )
                    .child(bar_segments),
            )
            .child(step_btn(2, "+", 1.0, Box::new(cb_inc)))
            .child(
                div()
                    .w(px(44.0))
                    .flex_none()
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(hex(theme::TEXT))
                    .text_right()
                    .child(display),
            )
            .into_any_element()
    }

    // ---------- Five Pages ----------

    fn render_general_page(&self, cx: &mut Context<Self>) -> Div {
        let skin_card = self.render_card(
            "皮肤与模型",
            Some("支持本地 PNG 与 Mojang 正版拉取"),
            vec![
                self.render_row(
                    "当前皮肤",
                    Some(&self.settings.skin_name),
                    self.render_button(
                        "pick-skin",
                        "导入本地 PNG",
                        false,
                        false,
                        |this, cx| this.pick_local_skin(cx),
                        cx,
                    ),
                ),
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .py(px(7.0))
                    .child(
                        div()
                            .w(px(108.0))
                            .flex_none()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(hex(theme::TEXT))
                            .child("正版 ID / UUID"),
                    )
                    .child(self.render_text_input(
                        "online-id",
                        ActiveField::OnlineId,
                        &self.online_id_input,
                        "输入 Java 版正版玩家名称或 32 位 UUID…",
                        None,
                        cx,
                    ))
                    .child(self.render_button(
                        "fetch-skin",
                        if self.fetching_skin { "获取中…" } else { "获取正版皮肤" },
                        true,
                        false,
                        |this, cx| this.start_fetch_skin(cx),
                        cx,
                    ))
                    .into_any_element(),
                self.render_row(
                    "手臂与姿势",
                    None,
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(self.render_segmented(
                            "arm",
                            &[("classic", "经典"), ("slim", "纤细")],
                            &self.settings.arm_model,
                            |this, v, cx| this.mutate(|s| s.arm_model = v.into(), "手臂模型已切换", cx),
                            cx,
                        ))
                        .child(self.render_segmented(
                            "posture",
                            &[("standing", "站立"), ("sitting", "坐下"), ("custom", "自定义")],
                            &self.settings.posture,
                            |this, v, cx| this.mutate(|s| s.posture = v.into(), "默认姿势已切换", cx),
                            cx,
                        ))
                        .child(self.render_segmented(
                            "typing",
                            &[("precise", "精准敲字"), ("alternating", "双手交替")],
                            &self.settings.typing_mode,
                            |this, v, cx| this.mutate(|s| s.typing_mode = v.into(), "敲字模式已更新", cx),
                            cx,
                        ))
                        .into_any_element(),
                ),
                self.render_row(
                    "头饰与主手",
                    None,
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(self.render_segmented(
                            "deco",
                            &[
                                ("none", "无"),
                                ("rabbit", "兔耳"),
                                ("cat", "猫耳"),
                                ("heart", "爱心"),
                                ("axolotl", "美西螈"),
                                ("lollipop", "棒棒糖"),
                            ],
                            &self.settings.decoration,
                            |this, v, cx| this.mutate(|s| s.decoration = v.into(), "头饰已更新", cx),
                            cx,
                        ))
                        .child(self.render_segmented(
                            "hand",
                            &[
                                ("right", "右手"),
                                ("left", "左手"),
                                ("mapped", "实际"),
                                ("reverse", "反向"),
                            ],
                            &self.settings.main_hand,
                            |this, v, cx| this.mutate(|s| s.main_hand = v.into(), "主手设置已更新", cx),
                            cx,
                        ))
                        .into_any_element(),
                ),
            ],
        );

        let desktop_card = self.render_card(
            "桌面行为",
            None,
            vec![
                self.render_row(
                    "保持窗口置顶",
                    None,
                    self.render_switch(
                        "sw-top",
                        self.settings.always_on_top,
                        |this, cx| this.mutate(|s| s.always_on_top = !s.always_on_top, "置顶状态已切换", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "完全鼠标穿透",
                    Some("悬停淡至 25% 透明"),
                    self.render_switch(
                        "sw-ct",
                        self.settings.click_through,
                        |this, cx| this.mutate(|s| s.click_through = !s.click_through, "鼠标穿透已切换", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "锁定双击",
                    Some("防误触打开面板"),
                    self.render_switch(
                        "sw-dbl",
                        self.settings.lock_double_click,
                        |this, cx| this.mutate(|s| s.lock_double_click = !s.lock_double_click, "双击锁定已切换", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "开机自动启动",
                    None,
                    self.render_switch(
                        "sw-auto",
                        self.settings.autostart,
                        |this, cx| this.mutate(|s| s.autostart = !s.autostart, "开机自启已更新", cx),
                        cx,
                    ),
                ),
            ],
        );

        let interact_card = self.render_card(
            "互动与动画",
            None,
            vec![
                self.render_row(
                    "缩放大小",
                    None,
                    self.render_stepper_slider(
                        "sl-scale",
                        (self.settings.scale * 100.0).round(),
                        65.0,
                        180.0,
                        5.0,
                        120.0,
                        format!("{}%", (self.settings.scale * 100.0).round() as i32),
                        |this, v, cx| this.mutate(|s| s.scale = v / 100.0, "缩放已更新", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "打字压低",
                    None,
                    self.render_stepper_slider(
                        "sl-squash",
                        self.settings.typing_squash,
                        0.0,
                        30.0,
                        2.0,
                        120.0,
                        format!("{}%", self.settings.typing_squash.round() as i32),
                        |this, v, cx| this.mutate(|s| s.typing_squash = v, "打字压低已更新", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "PAT 喵叫",
                    None,
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(self.render_stepper_slider(
                            "sl-pat",
                            self.settings.pat_volume as f32,
                            0.0,
                            100.0,
                            5.0,
                            84.0,
                            format!("{}%", self.settings.pat_volume),
                            |this, v, cx| this.mutate(|s| s.pat_volume = v.round() as u32, "喵叫音量已调整", cx),
                            cx,
                        ))
                        .child(self.render_switch(
                            "sw-pat",
                            self.settings.pat_enabled,
                            |this, cx| this.mutate(|s| s.pat_enabled = !s.pat_enabled, "PAT 喵叫已切换", cx),
                            cx,
                        ))
                        .into_any_element(),
                ),
                self.render_row(
                    "Q 版小人",
                    None,
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(self.render_stepper_slider(
                            "sl-chibi",
                            self.settings.chibi_body_scale,
                            50.0,
                            180.0,
                            5.0,
                            84.0,
                            format!("{}%", self.settings.chibi_body_scale.round() as i32),
                            |this, v, cx| this.mutate(|s| s.chibi_body_scale = v, "Q 版身体比例已更新", cx),
                            cx,
                        ))
                        .child(self.render_switch(
                            "sw-chibi",
                            self.settings.chibi,
                            |this, cx| this.mutate(|s| s.chibi = !s.chibi, "Q 版模式已切换", cx),
                            cx,
                        ))
                        .into_any_element(),
                ),
            ],
        );

        let toggles_card = self.render_card(
            "互动与表情细节",
            None,
            vec![
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .py(px(7.0))
                    .gap(px(16.0))
                    .child(self.inline_toggle("sw-tease", "可调戏", self.settings.tease_enabled, |this, cx| {
                        this.mutate(|s| s.tease_enabled = !s.tease_enabled, "可调戏已切换", cx)
                    }, cx))
                    .child(self.inline_toggle("sw-letters", "敲字字符", self.settings.typing_letters, |this, cx| {
                        this.mutate(|s| s.typing_letters = !s.typing_letters, "敲字字符已切换", cx)
                    }, cx))
                    .child(self.inline_toggle("sw-music", "音乐音符", self.settings.music_notes, |this, cx| {
                        this.mutate(|s| s.music_notes = !s.music_notes, "音乐音符已切换", cx)
                    }, cx))
                    .child(self.inline_toggle("sw-blink", "眨眼", self.settings.da_blink, |this, cx| {
                        this.mutate(|s| s.da_blink = !s.da_blink, "眨眼已切换", cx)
                    }, cx))
                    .child(self.inline_toggle("sw-breath", "呼吸动画", self.settings.breathing_animation, |this, cx| {
                        this.mutate(|s| s.breathing_animation = !s.breathing_animation, "呼吸动画已切换", cx)
                    }, cx))
                    .into_any_element(),
            ],
        );

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(skin_card)
            .child(
                div()
                    .flex()
                    .gap(px(12.0))
                    .child(div().flex_1().child(desktop_card))
                    .child(div().flex_1().child(interact_card)),
            )
            .child(toggles_card)
    }

    fn inline_toggle(
        &self,
        id: &'static str,
        label: &str,
        checked: bool,
        on_click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(hex(theme::TEXT))
                    .child(label.to_string()),
            )
            .child(self.render_switch(id, checked, on_click, cx))
            .into_any_element()
    }

    fn render_pose_page(&self, cx: &mut Context<Self>) -> Div {
        let custom_on = self.settings.posture == "custom";
        let ctrl_card = self.render_card(
            "自定义姿态控制",
            Some("站姿与坐姿分别保存 · 单击 ±1°（按住 Shift ±5°）"),
            vec![
                self.render_row(
                    "启用自定义姿态",
                    Some("开启后接管骨骼姿态，关闭则返回预设站姿/坐姿"),
                    self.render_switch(
                        "sw-custom-pose",
                        custom_on,
                        |this, cx| {
                            this.mutate(
                                |s| {
                                    s.posture = if s.posture == "custom" {
                                        s.custom_base.clone()
                                    } else {
                                        "custom".into()
                                    };
                                },
                                "自定义姿态状态已切换",
                                cx,
                            )
                        },
                        cx,
                    ),
                ),
                self.render_row(
                    "基础姿态",
                    None,
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(self.render_segmented(
                            "pose-base",
                            &[("standing", "站姿"), ("sitting", "坐姿")],
                            &self.settings.custom_base,
                            |this, v, cx| {
                                this.mutate(
                                    |s| {
                                        s.custom_base = v.into();
                                        s.posture = "custom".into();
                                    },
                                    "已切换基础姿态",
                                    cx,
                                )
                            },
                            cx,
                        ))
                        .child(self.render_button(
                            "pose-reset",
                            "姿态归零",
                            false,
                            false,
                            |this, cx| {
                                this.mutate(
                                    |s| {
                                        *s.active_custom_pose_mut() = settings::CustomPose::default();
                                        s.posture = "custom".into();
                                    },
                                    "当前基础姿态已归零",
                                    cx,
                                )
                            },
                            cx,
                        ))
                        .into_any_element(),
                ),
            ],
        );

        let pose = self.settings.active_custom_pose().clone();
        let mut joint_rows: Vec<AnyElement> = Vec::with_capacity(6);
        let axis_ids: [[&'static str; 3]; 6] = [
            ["p0x", "p0y", "p0z"],
            ["p1x", "p1y", "p1z"],
            ["p2x", "p2y", "p2z"],
            ["p3x", "p3y", "p3z"],
            ["p4x", "p4y", "p4z"],
            ["p5x", "p5y", "p5z"],
        ];
        let axis_names = ["X", "Y", "Z"];
        for (row_idx, &(_, part_cn)) in POSE_PARTS.iter().enumerate() {
            let vals = pose.row(row_idx);
            let mut row_div = div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .py(px(8.0))
                .child(
                    div()
                        .w(px(46.0))
                        .flex_none()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(hex(theme::TEXT))
                        .child(part_cn),
                );
            for axis in 0..3 {
                let v = vals[axis].round();
                let label = if v > 0.0 {
                    format!("+{}°", v as i32)
                } else {
                    format!("{}°", v as i32)
                };
                row_div = row_div.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .flex_1()
                        .child(
                            div()
                                .w(px(12.0))
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(hex(theme::MUTED))
                                .child(axis_names[axis]),
                        )
                        .child(self.render_stepper_slider(
                            axis_ids[row_idx][axis],
                            v,
                            -180.0,
                            180.0,
                            1.0,
                            118.0,
                            label,
                            move |this, next_v, cx| {
                                this.mutate(
                                    |s| {
                                        s.active_custom_pose_mut().row_mut(row_idx)[axis] = next_v;
                                        s.posture = "custom".into();
                                    },
                                    "关节角度已实时应用",
                                    cx,
                                )
                            },
                            cx,
                        )),
                );
            }
            joint_rows.push(row_div.into_any_element());
        }

        let joints_card = self.render_card("六关节三轴精调", Some("范围 −180° 至 +180°"), joint_rows);

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(ctrl_card)
            .child(joints_card)
    }

    fn render_vision_page(&self, cx: &mut Context<Self>) -> Div {
        let gaze_card = self.render_card(
            "视线跟随鼠标",
            Some("灵敏度、转动范围与中心偏移"),
            vec![
                self.render_row(
                    "跟随鼠标",
                    None,
                    self.render_switch(
                        "sw-track",
                        self.settings.track_mouse,
                        |this, cx| this.mutate(|s| s.track_mouse = !s.track_mouse, "视线跟随已切换", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "水平灵敏度",
                    None,
                    self.render_stepper_slider(
                        "sl-hsx",
                        self.settings.head_sensitivity_x,
                        0.0,
                        300.0,
                        5.0,
                        220.0,
                        format!("{}%", self.settings.head_sensitivity_x.round() as i32),
                        |this, v, cx| this.mutate(|s| s.head_sensitivity_x = v, "水平灵敏度已更新", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "垂直灵敏度",
                    None,
                    self.render_stepper_slider(
                        "sl-hsy",
                        self.settings.head_sensitivity_y,
                        0.0,
                        300.0,
                        5.0,
                        220.0,
                        format!("{}%", self.settings.head_sensitivity_y.round() as i32),
                        |this, v, cx| this.mutate(|s| s.head_sensitivity_y = v, "垂直灵敏度已更新", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "水平转动范围",
                    None,
                    self.render_stepper_slider(
                        "sl-hrx",
                        self.settings.head_range_x,
                        0.0,
                        85.0,
                        2.0,
                        220.0,
                        format!("±{}°", self.settings.head_range_x.round() as i32),
                        |this, v, cx| this.mutate(|s| s.head_range_x = v, "水平范围已更新", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "垂直转动范围",
                    None,
                    self.render_stepper_slider(
                        "sl-hry",
                        self.settings.head_range_y,
                        0.0,
                        85.0,
                        2.0,
                        220.0,
                        format!("±{}°", self.settings.head_range_y.round() as i32),
                        |this, v, cx| this.mutate(|s| s.head_range_y = v, "垂直范围已更新", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "水平 / 垂直中心",
                    Some("负值偏左/抬头，正值偏右/低头"),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.0))
                        .child(self.render_stepper_slider(
                            "sl-hcx",
                            self.settings.head_center_x,
                            -60.0,
                            60.0,
                            2.0,
                            100.0,
                            format!("{:+}°", self.settings.head_center_x.round() as i32),
                            |this, v, cx| this.mutate(|s| s.head_center_x = v, "水平中心已更新", cx),
                            cx,
                        ))
                        .child(self.render_stepper_slider(
                            "sl-hcy",
                            self.settings.head_center_y,
                            -60.0,
                            60.0,
                            2.0,
                            100.0,
                            format!("{:+}°", self.settings.head_center_y.round() as i32),
                            |this, v, cx| this.mutate(|s| s.head_center_y = v, "垂直中心已更新", cx),
                            cx,
                        ))
                        .into_any_element(),
                ),
            ],
        );

        let kb_card = self.render_card(
            "键盘互动",
            None,
            vec![
                self.render_row(
                    "全局键盘互动",
                    Some("坐下时跟随键盘输入敲击桌面键盘"),
                    self.render_switch(
                        "sw-kben",
                        self.settings.keyboard_enabled,
                        |this, cx| this.mutate(|s| s.keyboard_enabled = !s.keyboard_enabled, "键盘互动已切换", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "hyp 快速聊天",
                    Some("输入半角 # 自动替换为 /p chat "),
                    self.render_switch(
                        "sw-hyp",
                        self.settings.hyp_quick_chat,
                        |this, cx| this.mutate(|s| s.hyp_quick_chat = !s.hyp_quick_chat, "快速聊天已切换", cx),
                        cx,
                    ),
                ),
            ],
        );

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(gaze_card)
            .child(kb_card)
    }

    fn render_game_page(&self, cx: &mut Context<Self>) -> Div {
        let mut aspect_picker = div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .w(px(230.0))
            .child(
                div()
                    .id("aspect-trigger")
                    .h(px(32.0))
                    .px(px(10.0))
                    .rounded(px(theme::RADIUS_CARD))
                    .bg(hex(theme::SUBTLE_BG))
                    .hover(|s| s.bg(hex(theme::HOVER_BG)))
                    .border_1()
                    .border_color(hex(theme::BORDER))
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(12.0))
                    .text_color(hex(theme::TEXT))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _ev, _win, cx| {
                        this.aspect_dropdown_open = !this.aspect_dropdown_open;
                        this.cape_dropdown_open = false;
                        cx.notify();
                    }))
                    .child(self.aspect_display_label())
                    .child(div().text_color(hex(theme::MUTED)).child("▾")),
            );
        if self.aspect_dropdown_open {
            let mut menu = div()
                .flex()
                .flex_wrap()
                .gap(px(4.0))
                .p(px(6.0))
                .rounded(px(theme::RADIUS_CARD))
                .bg(hex(theme::CANVAS))
                .border_1()
                .border_color(hex(theme::BORDER));
            for (i, &opt) in ASPECT_OPTIONS.iter().enumerate() {
                let active = self.settings.lunar_aspect == opt;
                menu = menu.child(
                    div()
                        .id(("aspect-opt", i))
                        .px(px(8.0))
                        .py(px(4.0))
                        .rounded(px(theme::RADIUS_INNER))
                        .text_size(px(11.5))
                        .cursor_pointer()
                        .bg(hex(if active { theme::ACCENT } else { theme::SUBTLE_BG }))
                        .text_color(hex(if active { theme::WHITE } else { theme::TEXT }))
                        .on_click(cx.listener(move |this, _ev, _win, cx| {
                            this.aspect_dropdown_open = false;
                            this.mutate(|s| s.lunar_aspect = opt.into(), "假全屏比例已切换", cx);
                        }))
                        .child(if opt == "auto" {
                            "自动"
                        } else if opt == "custom" {
                            "自定义"
                        } else {
                            opt
                        }),
                );
            }
            aspect_picker = aspect_picker.child(menu);
        }

        let mut fps_seg = div()
            .flex()
            .items_center()
            .gap(px(2.0))
            .p(px(2.0))
            .bg(hex(theme::SUBTLE_BG))
            .border_1()
            .border_color(hex(theme::BORDER))
            .rounded(px(theme::RADIUS_CARD));
        for (i, &fps) in FPS_OPTIONS.iter().enumerate() {
            let active = self.settings.fps == fps;
            fps_seg = fps_seg.child(
                div()
                    .id(("fps-opt", i))
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(theme::RADIUS_INNER))
                    .text_size(px(11.5))
                    .cursor_pointer()
                    .when(active, |d| {
                        d.bg(hex(theme::CANVAS))
                            .border_1()
                            .border_color(hex(theme::BORDER))
                            .text_color(hex(theme::TEXT))
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(!active, |d| d.text_color(hex(theme::MUTED)))
                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                        this.mutate(|s| s.fps = fps, "帧率已更新", cx);
                    }))
                    .child(fps.to_string()),
            );
        }

        let lunar_card = self.render_card(
            "Lunar 假全屏（F11）",
            Some("仅绑定 LWJGL / GLFW · 多屏自适应"),
            vec![
                self.render_row(
                    "启用 F11 拦截",
                    Some("关闭游戏自动恢复任务栏与窗口"),
                    self.render_switch(
                        "sw-lunar",
                        self.settings.lunar_fullscreen,
                        |this, cx| {
                            this.mutate(
                                |s| s.lunar_fullscreen = !s.lunar_fullscreen,
                                "Lunar 假全屏开关已更新",
                                cx,
                            )
                        },
                        cx,
                    ),
                ),
                self.render_row("屏幕比例", None, aspect_picker.into_any_element()),
                self.render_row(
                    "自定义比例",
                    None,
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(self.render_text_input(
                            "aspect-w",
                            ActiveField::AspectW,
                            &self.aspect_w_input,
                            "16",
                            Some(60.0),
                            cx,
                        ))
                        .child(div().text_color(hex(theme::MUTED)).child(":"))
                        .child(self.render_text_input(
                            "aspect-h",
                            ActiveField::AspectH,
                            &self.aspect_h_input,
                            "9",
                            Some(60.0),
                            cx,
                        ))
                        .child(self.render_button(
                            "apply-aspect",
                            "应用",
                            false,
                            true,
                            |this, cx| {
                                this.active_field = ActiveField::AspectW;
                                this.commit_active_field(cx);
                                this.active_field = ActiveField::None;
                            },
                            cx,
                        ))
                        .into_any_element(),
                ),
                self.render_row("目标帧率", None, fps_seg.into_any_element()),
            ],
        );

        let mut cape_picker = div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .w(px(260.0))
            .child(
                div()
                    .id("cape-trigger")
                    .h(px(32.0))
                    .px(px(10.0))
                    .rounded(px(theme::RADIUS_CARD))
                    .bg(hex(theme::SUBTLE_BG))
                    .hover(|s| s.bg(hex(theme::HOVER_BG)))
                    .border_1()
                    .border_color(hex(theme::BORDER))
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(12.0))
                    .text_color(hex(theme::TEXT))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _ev, _win, cx| {
                        this.cape_dropdown_open = !this.cape_dropdown_open;
                        this.aspect_dropdown_open = false;
                        cx.notify();
                    }))
                    .child(self.cape_display_label())
                    .child(div().text_color(hex(theme::MUTED)).child("▾")),
            );
        if self.cape_dropdown_open {
            let mut list = div()
                .id("cape-scroll")
                .max_h(px(180.0))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .p(px(4.0))
                .rounded(px(theme::RADIUS_CARD))
                .bg(hex(theme::CANVAS))
                .border_1()
                .border_color(hex(theme::BORDER));
            let mut items: Vec<(String, String)> = vec![
                ("account".into(), "跟随正版账号".into()),
                ("none".into(), "无披风".into()),
            ];
            for c in &self.capes {
                items.push((c.id.clone(), c.display_name()));
            }
            for (i, (cid, label)) in items.into_iter().enumerate() {
                let active = self.settings.cape_choice == cid;
                list = list.child(
                    div()
                        .id(("cape-item", i))
                        .px(px(8.0))
                        .py(px(5.0))
                        .rounded(px(theme::RADIUS_INNER))
                        .text_size(px(11.5))
                        .cursor_pointer()
                        .bg(hex(if active { theme::ACCENT } else { theme::CANVAS }))
                        .hover(|s| {
                            s.bg(hex(if active {
                                theme::ACCENT
                            } else {
                                theme::HOVER_BG
                            }))
                        })
                        .text_color(hex(if active { theme::WHITE } else { theme::TEXT }))
                        .on_click(cx.listener(move |this, _ev, _win, cx| {
                            this.cape_dropdown_open = false;
                            let choice = cid.clone();
                            this.mutate(
                                |s| {
                                    s.cape_choice = choice.clone();
                                    if choice != "none" {
                                        s.show_cape = true;
                                    }
                                },
                                "披风已实时切换",
                                cx,
                            );
                        }))
                        .child(label),
                );
            }
            cape_picker = cape_picker.child(list);
        }

        let cape_card = self.render_card(
            "披风与待机动作",
            None,
            vec![
                self.render_row(
                    "显示披风",
                    None,
                    self.render_switch(
                        "sw-cape",
                        self.settings.show_cape,
                        |this, cx| this.mutate(|s| s.show_cape = !s.show_cape, "披风显示已切换", cx),
                        cx,
                    ),
                ),
                self.render_row("披风选择", None, cape_picker.into_any_element()),
                self.render_row(
                    "外层皮肤",
                    Some("显示帽子、衣袖等第二层贴图"),
                    self.render_switch(
                        "sw-outer",
                        self.settings.outer_layer,
                        |this, cx| this.mutate(|s| s.outer_layer = !s.outer_layer, "外层皮肤已切换", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "待机小动作",
                    None,
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.0))
                        .child(self.inline_toggle("sw-stretch", "伸懒腰", self.settings.occasional_stretch, |this, cx| {
                            this.mutate(|s| s.occasional_stretch = !s.occasional_stretch, "伸懒腰已切换", cx)
                        }, cx))
                        .child(self.inline_toggle("sw-tilt", "歪头", self.settings.occasional_tilt, |this, cx| {
                            this.mutate(|s| s.occasional_tilt = !s.occasional_tilt, "歪头已切换", cx)
                        }, cx))
                        .child(self.inline_toggle("sw-sleepy", "犯困", self.settings.occasional_sleepy, |this, cx| {
                            this.mutate(|s| s.occasional_sleepy = !s.occasional_sleepy, "犯困已切换", cx)
                        }, cx))
                        .into_any_element(),
                ),
            ],
        );

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(lunar_card)
            .child(cape_card)
    }

    fn render_style_page(&self, cx: &mut Context<Self>) -> Div {
        let kb_swatch = theme::rgb_from_hex(&self.kb_color_input, 0x83878A);
        let bg_swatch = theme::rgb_from_hex(&self.bg_color_input, theme::CANVAS);

        let kb_card = self.render_card(
            "键盘外观",
            Some("仅影响坐姿敲字时的桌面键盘模型"),
            vec![
                self.render_row(
                    "键盘样式",
                    None,
                    self.render_segmented(
                        "kb-style",
                        &[
                            ("simple", "简洁"),
                            ("detailed", "细节"),
                            ("mechanical", "立体 74 键机械键盘"),
                        ],
                        &self.settings.keyboard_style,
                        |this, v, cx| this.mutate(|s| s.keyboard_style = v.into(), "键盘样式已切换", cx),
                        cx,
                    ),
                ),
                self.render_row(
                    "键盘色号",
                    Some("十六进制色号，按 Enter 或点击应用"),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .w(px(22.0))
                                .h(px(22.0))
                                .rounded(px(theme::RADIUS_INNER))
                                .bg(kb_swatch)
                                .border_1()
                                .border_color(hex(theme::BORDER)),
                        )
                        .child(self.render_text_input(
                            "kb-color",
                            ActiveField::KeyboardColor,
                            &self.kb_color_input,
                            "#83878A",
                            Some(104.0),
                            cx,
                        ))
                        .child(self.render_button(
                            "apply-kb-color",
                            "应用",
                            false,
                            true,
                            |this, cx| {
                                this.active_field = ActiveField::KeyboardColor;
                                this.commit_active_field(cx);
                                this.active_field = ActiveField::None;
                            },
                            cx,
                        ))
                        .into_any_element(),
                ),
            ],
        );

        let bg_display = if self.settings.panel_bg_image.is_empty() {
            "未选择图片（支持 PNG / JPG，cover 铺满）".to_string()
        } else {
            self.settings.panel_bg_image.clone()
        };

        let console_card = self.render_card(
            "控制台外观",
            Some("GitHub Light 浅白风格"),
            vec![
                self.render_row(
                    "控制台底色",
                    None,
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .w(px(22.0))
                                .h(px(22.0))
                                .rounded(px(theme::RADIUS_INNER))
                                .bg(bg_swatch)
                                .border_1()
                                .border_color(hex(theme::BORDER)),
                        )
                        .child(self.render_text_input(
                            "bg-color",
                            ActiveField::PanelBgColor,
                            &self.bg_color_input,
                            "#FFFFFF",
                            Some(104.0),
                            cx,
                        ))
                        .child(self.render_button(
                            "apply-bg-color",
                            "应用",
                            false,
                            true,
                            |this, cx| {
                                this.active_field = ActiveField::PanelBgColor;
                                this.commit_active_field(cx);
                                this.active_field = ActiveField::None;
                            },
                            cx,
                        ))
                        .child(self.render_button(
                            "reset-bg-color",
                            "恢复默认",
                            false,
                            true,
                            |this, cx| {
                                this.bg_color_input = "#FFFFFF".into();
                                this.mutate(
                                    |s| {
                                        s.panel_bg_color = "#FFFFFF".into();
                                        s.panel_bg_image.clear();
                                        s.panel_bg_opacity = 35;
                                    },
                                    "已恢复默认浅白外观",
                                    cx,
                                )
                            },
                            cx,
                        ))
                        .into_any_element(),
                ),
                self.render_row(
                    "背景叠图",
                    Some(&bg_display),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(self.render_button(
                            "pick-bg",
                            "选择图片",
                            false,
                            true,
                            |this, cx| this.pick_bg_image(cx),
                            cx,
                        ))
                        .child(self.render_button(
                            "clear-bg",
                            "清除",
                            false,
                            true,
                            |this, cx| {
                                this.mutate(|s| s.panel_bg_image.clear(), "已清除背景图片", cx)
                            },
                            cx,
                        ))
                        .into_any_element(),
                ),
                self.render_row(
                    "图片透明度",
                    None,
                    self.render_stepper_slider(
                        "sl-bgop",
                        self.settings.panel_bg_opacity as f32,
                        0.0,
                        100.0,
                        5.0,
                        220.0,
                        format!("{}%", self.settings.panel_bg_opacity),
                        |this, v, cx| {
                            this.mutate(|s| s.panel_bg_opacity = v.round() as u32, "背景透明度已更新", cx)
                        },
                        cx,
                    ),
                ),
            ],
        );

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(kb_card)
            .child(console_card)
    }

    // ---------- Shell Layout (Narrow 164px Rail + Topbar + Scrollable Body + Dock) ----------

    fn render_rail(&self, cx: &mut Context<Self>) -> Div {
        let mut nav = div().flex().flex_col().gap(px(2.0)).flex_1();
        for (i, p) in Page::ALL.into_iter().enumerate() {
            let active = self.page == p;
            let item = div()
                .id(("nav", i))
                .relative()
                .flex()
                .items_center()
                .gap(px(9.0))
                .px(px(10.0))
                .py(px(7.0))
                .rounded(px(theme::RADIUS_CARD))
                .text_size(px(13.0))
                .cursor_pointer()
                .when(active, |d| {
                    d.bg(hex(theme::NAV_ACTIVE_BG))
                        .text_color(hex(theme::TEXT))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(
                            div()
                                .absolute()
                                .left(px(-6.0))
                                .top(px(6.0))
                                .bottom(px(6.0))
                                .w(px(3.0))
                                .rounded(px(2.0))
                                .bg(hex(theme::ACCENT)),
                        )
                })
                .when(!active, |d| {
                    d.text_color(hex(theme::TEXT_2))
                        .hover(|s| s.bg(hex(theme::HOVER_BG)).text_color(hex(theme::TEXT)))
                })
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.page = p;
                    this.cape_dropdown_open = false;
                    this.aspect_dropdown_open = false;
                    cx.notify();
                }))
                .child(
                    div()
                        .w(px(16.0))
                        .text_center()
                        .text_color(hex(if active { theme::TEXT } else { theme::MUTED }))
                        .child(p.icon()),
                )
                .child(p.label_cn());
            nav = nav.child(item);
        }

        div()
            .w(px(theme::RAIL_WIDTH))
            .flex_none()
            .h_full()
            .bg(hex(theme::SUBTLE_BG))
            .border_r_1()
            .border_color(hex(theme::BORDER))
            .flex()
            .flex_col()
            .px(px(10.0))
            .pt(px(14.0))
            .pb(px(12.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .px(px(6.0))
                    .pb(px(14.0))
                    .mb(px(10.0))
                    .border_b_1()
                    .border_color(hex(theme::BORDER_MUTED))
                    .child(
                        div()
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded(px(theme::RADIUS_CARD))
                            .bg(hex(theme::CANVAS))
                            .border_1()
                            .border_color(hex(theme::BORDER))
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_none()
                            .child(
                                div()
                                    .w(px(10.0))
                                    .h(px(10.0))
                                    .rounded(px(2.0))
                                    .bg(hex(theme::TEXT)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(hex(theme::TEXT))
                                    .child("MC 桌宠"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(hex(theme::MUTED))
                                    .child("控制台"),
                            ),
                    ),
            )
            .child(nav)
            .child(
                div()
                    .pt(px(10.0))
                    .border_t_1()
                    .border_color(hex(theme::BORDER_MUTED))
                    .child(
                        div()
                            .id("open-github")
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(8.0))
                            .py(px(6.0))
                            .rounded(px(theme::RADIUS_CARD))
                            .bg(hex(theme::CANVAS))
                            .hover(|s| s.bg(hex(theme::HOVER_BG)))
                            .border_1()
                            .border_color(hex(theme::BORDER))
                            .text_size(px(11.5))
                            .text_color(hex(theme::MUTED))
                            .cursor_pointer()
                            .on_click(|_ev, _win, _cx| {
                                settings::open_external_url(
                                    "https://github.com/DLmember/Minecraft-Desktop-Pet",
                                );
                            })
                            .child("↗ GitHub")
                            .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
                    ),
            )
    }
}

impl Render for ConsoleView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let canvas_bg = theme::rgb_from_hex(&self.settings.panel_bg_color, theme::CANVAS);
        let page_content = match self.page {
            Page::General => self.render_general_page(cx),
            Page::Pose => self.render_pose_page(cx),
            Page::Vision => self.render_vision_page(cx),
            Page::Game => self.render_game_page(cx),
            Page::Style => self.render_style_page(cx),
        };

        let mut main_pane = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(canvas_bg)
            .flex()
            .flex_col();

        if !self.settings.panel_bg_image.is_empty() && self.settings.panel_bg_opacity > 0 {
            let p = PathBuf::from(&self.settings.panel_bg_image);
            if p.is_file() {
                main_pane = main_pane.child(
                    img(p)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .opacity(self.settings.panel_bg_opacity as f32 / 100.0),
                );
            }
        }

        main_pane = main_pane
            .child(
                // Top Bar
                div()
                    .h(px(theme::TOPBAR_HEIGHT))
                    .flex_none()
                    .px(px(22.0))
                    .bg(hex(theme::SUBTLE_BG))
                    .border_b_1()
                    .border_color(hex(theme::BORDER))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(hex(theme::TEXT))
                                    .child(self.page.title_cn()),
                            )
                            .child(div().text_size(px(11.0)).text_color(hex(theme::MUTED)).child("/"))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(hex(theme::MUTED))
                                    .child(self.page.title_en()),
                            ),
                    ),
            )
            .child(
                // Scrollable Content Area
                div()
                    .id("main-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(22.0))
                    .py(px(16.0))
                    .child(page_content),
            )
            .child(
                // Bottom Sync Dock (no telemetry)
                div()
                    .h(px(theme::DOCK_HEIGHT))
                    .flex_none()
                    .px(px(22.0))
                    .bg(hex(theme::SUBTLE_BG))
                    .border_t_1()
                    .border_color(hex(theme::BORDER))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .text_size(px(11.5))
                            .text_color(hex(theme::MUTED))
                            .child(
                                div()
                                    .w(px(7.0))
                                    .h(px(7.0))
                                    .rounded(px(4.0))
                                    .bg(hex(theme::GREEN_HOVER)),
                            )
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(hex(theme::TEXT_2))
                                    .child(self.status.clone()),
                            )
                            .child("·")
                            .child("更改实时同步至桌宠"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(self.render_button(
                                "btn-restart",
                                "重启桌宠",
                                false,
                                false,
                                |this, cx| {
                                    this.persist("正在重启桌宠…", cx);
                                    if let Err(e) = settings::restart_pet() {
                                        this.status = e;
                                        cx.notify();
                                    } else {
                                        this.status = "桌宠已重启".into();
                                        cx.notify();
                                    }
                                },
                                cx,
                            ))
                            .child(self.render_button(
                                "btn-save",
                                "立即保存",
                                true,
                                false,
                                |this, cx| this.persist("设置已保存并同步", cx),
                                cx,
                            )),
                    ),
            );

        div()
            .id("root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .size_full()
            .flex()
            .bg(hex(theme::CANVAS))
            .text_color(hex(theme::TEXT))
            .font_family("Microsoft YaHei UI")
            .child(self.render_rail(cx))
            .child(main_pane)
    }
}
