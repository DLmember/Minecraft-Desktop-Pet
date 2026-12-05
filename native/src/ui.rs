use super::*;
use windows_sys::Win32::UI::Controls::Dialogs::*;
const SLIDER_IDS: [i32; 10] = [200, 201, 202, 203, 204, 205, 206, 211, 212, 213];
const SS_PATHELLIPSIS: u32 = 0x8000;
const SS_RIGHT: u32 = 2;
const TBM_GETPOS: u32 = WM_USER;
impl App {
    unsafe fn control(
        &mut self,
        class: &str,
        text: &str,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        id: i32,
    ) -> HWND {
        let d = self.panel_scale;
        let hwnd = CreateWindowExW(
            0,
            wide(class).as_ptr(),
            wide(text).as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            (x as f32 * d) as i32,
            (y as f32 * d) as i32,
            (w as f32 * d) as i32,
            (h as f32 * d) as i32,
            self.panel,
            id as usize as HMENU,
            GetModuleHandleW(null()),
            null(),
        );
        self.layout.push((hwnd, [x, y, w, h]));
        self.page_controls.push((hwnd, self.building_page));
        SendMessageW(hwnd, WM_SETFONT, self.font as usize, 1);
        if id != 0 {
            self.controls.push((id, hwnd));
        }
        hwnd
    }
    pub(super) unsafe fn show_panel(&mut self) {
        // 优先启动原生 GPUI 控制台（零 WebView2 依赖）；诊断模式除外。
        if !self.diagnostic {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    let candidates = [
                        dir.join("gpui-console.exe"),
                        dir.join("console").join("gpui-console.exe"),
                    ];
                    for console_exe in candidates {
                        if console_exe.is_file() {
                            let verb = wide("open");
                            let file = wide(&console_exe.to_string_lossy());
                            let work_dir = console_exe.parent().unwrap_or(dir);
                            let dir_w = wide(&work_dir.to_string_lossy());
                            let result = ShellExecuteW(
                                self.hwnd,
                                verb.as_ptr(),
                                file.as_ptr(),
                                null(),
                                dir_w.as_ptr(),
                                SW_SHOWNORMAL,
                            );
                            if result as isize > 32 {
                                return;
                            }
                        }
                    }
                }
            }
        }
        if !self.panel.is_null() {
            ShowWindow(self.panel, SW_RESTORE);
            SetForegroundWindow(self.panel);
            return;
        }
        self.apply_theme();
        let class = wide("MinecraftDesktopPetSettings");
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(super::wndproc);
        wc.hInstance = GetModuleHandleW(null());
        wc.hIcon = self.icon;
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        wc.hbrBackground = GetStockObject(WHITE_BRUSH) as HBRUSH;
        wc.lpszClassName = class.as_ptr();
        RegisterClassExW(&wc);
        let d = self.panel_fit(
            MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST),
            self.dpi,
        );
        self.panel_scale = d;
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: (760. * d) as i32,
            bottom: (660. * d) as i32,
        };
        AdjustWindowRectExForDpi(
            &mut rect,
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            0,
            0,
            (d * 96.) as u32,
        );
        self.panel = CreateWindowExW(
            WS_EX_ACCEPTFILES,
            class.as_ptr(),
            wide(&format!("{} · 控制台", product_title())).as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            rect.right - rect.left,
            rect.bottom - rect.top,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if !self.font.is_null() {
            DeleteObject(self.font);
        }
        self.font = CreateFontW(
            (-16. * d) as i32,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            CLEARTYPE_QUALITY as u32,
            DEFAULT_PITCH as u32,
            wide("Microsoft YaHei UI").as_ptr(),
        );
        self.controls.clear();
        self.layout.clear();
        self.page_controls.clear();
        self.building_page = 4;
        for (i, text) in ["常规", "视线与角度", "其他设置", "界面"].iter().enumerate() {
            self.control(
                "BUTTON",
                text,
                BS_RADIOBUTTON as u32 | BS_PUSHLIKE as u32 | WS_TABSTOP,
                24 + i as i32 * 180,
                16,
                170,
                34,
                150 + i as i32,
            );
        }
        self.building_page = 0;
        // General page: uniform 36px row pitch and aligned labels/inputs.
        self.control("STATIC", "皮肤", 0, 24, 82, 110, 24, 0);
        self.control("STATIC", "", SS_PATHELLIPSIS, 150, 82, 325, 24, 300);
        self.control("BUTTON", "导入皮肤…", BS_PUSHBUTTON as u32 | WS_TABSTOP, 490, 76, 120, 30, 101);
        self.control("BUTTON", "恢复内置", BS_PUSHBUTTON as u32 | WS_TABSTOP, 624, 76, 110, 30, 102);
        let input = self.control("EDIT", &self.online_id.clone(), WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32, 150, 112, 325, 30, 330);
        SendMessageW(input, EM_SETLIMITTEXT, 36, 0);
        SendMessageW(input, 0x1501, 0, wide("Java 版用户名或 UUID").as_ptr() as isize);
        self.control("BUTTON", "获取皮肤", BS_PUSHBUTTON as u32 | WS_TABSTOP, 490, 112, 120, 30, 104);
        self.control("BUTTON", "自选披风", BS_PUSHBUTTON as u32 | WS_TABSTOP, 624, 112, 110, 30, 188);
        self.control("STATIC", &self.online_notice.clone(), 0, 150, 144, 584, 24, 333);
        self.control("STATIC", "手臂", 0, 24, 168, 110, 24, 0);
        self.radio("经典（4 px）", 150, 164, 155, 114);
        self.radio("纤细（3 px）", 330, 164, 155, 115);
        self.control("STATIC", "姿势", 0, 24, 200, 110, 24, 0);
        self.radio("站立", 150, 196, 100, 110);
        self.radio("坐下", 260, 196, 100, 111);
        self.radio("自定义", 370, 196, 115, 116);
        self.control("STATIC", "敲字", 0, 24, 232, 110, 24, 0);
        self.radio("精准按键", 150, 228, 155, 112);
        self.radio("双手交替", 330, 228, 155, 113);
        self.control("STATIC", "主手", 0, 24, 264, 110, 24, 0);
        self.radio("右手挥动", 150, 260, 140, 118);
        self.radio("左手挥动", 295, 260, 140, 119);
        self.radio("实际映射", 440, 260, 140, 165);
        self.radio("反向映射", 585, 260, 149, 166);
        self.control("STATIC", "桌面", 0, 24, 296, 110, 24, 0);
        self.check("保持置顶", 150, 292, 126, 120);
        self.check("完全鼠标穿透", 286, 292, 170, 121);
        self.check("锁定双击", 470, 292, 160, 183);
        self.control("STATIC", "键盘", 0, 24, 328, 110, 24, 0);
        self.check("全局键盘互动", 150, 324, 170, 122);
        self.check("hyp快速队伍聊天", 330, 324, 220, 137);
        self.control("STATIC", "# → /p chat", 0, 555, 328, 179, 24, 0);

        self.control("STATIC", "动画", 0, 24, 360, 110, 24, 0);
        self.check("DA眨眼（需修改过皮肤）", 150, 356, 218, 163);
        self.check("DA扭腰", 371, 356, 78, 164);
        self.check("邦友的酒", 452, 356, 91, 189);
        self.check("敲字浮现字", 546, 356, 99, 167);
        self.check("可调戏", 648, 356, 86, 172);
        self.control("STATIC", "大小", 0, 24, 424, 110, 24, 0);
        self.slider(200, 150, 420, 490, 65, 180);
        self.control("STATIC", "", SS_RIGHT, 650, 424, 84, 24, 310);
        self.control("STATIC", "打字压低", 0, 24, 456, 120, 24, 0);
        self.slider(211, 150, 452, 490, 0, 30);
        self.control("STATIC", "", SS_RIGHT, 650, 456, 84, 24, 611);
        self.control("STATIC", "Q版身体大小", 0, 24, 488, 125, 24, 0);
        self.slider(212, 150, 484, 330, 50, 180);
        self.check("Q版小人", 600, 484, 134, 139);
        self.control("STATIC", "", SS_RIGHT, 490, 488, 84, 24, 612);
        // PAT喵！与音效大小（2.5.2 的动画行已满，放在原本「其他」这一行）
        self.control("STATIC", "音效大小", 0, 24, 520, 100, 24, 0);
        self.check("PAT喵！", 150, 516, 110, 182);
        self.slider(213, 280, 516, 300, 0, 100);
        self.control("STATIC", "", SS_RIGHT, 600, 520, 84, 24, 613);
        self.control("STATIC", "其他", 0, 24, 556, 110, 24, 0);
        self.check("播放音乐时冒音符", 150, 552, 260, 171);
        self.check("随 Windows 登录自动启动", 430, 552, 304, 160);
        self.check("呼吸动画", 150, 388, 124, 173);
        self.check("偶尔伸懒腰", 282, 388, 146, 175);
        self.check("偶尔歪头", 436, 388, 138, 176);
        self.check("偶尔犯困", 582, 388, 152, 177);
        self.building_page = 1;
        self.control("STATIC", "整体角度偏移", 0, 24, 78, 280, 24, 0);
        self.control(
            "BUTTON",
            "角度归零",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            624,
            72,
            110,
            30,
            133,
        );
        for (i, label) in ["前后俯仰 · X", "左右转向 · Y", "左右倾斜 · Z"]
            .iter()
            .enumerate()
        {
            let y = 122 + i as i32 * 43;
            self.control("STATIC", label, 0, 24, y, 160, 24, 0);
            self.slider(208 + i as i32, 180, y - 3, 445, -180, 180);
            self.control("STATIC", "", SS_RIGHT, 636, y, 98, 24, 608 + i as i32);
        }
        self.check("视线跟随鼠标", 24, 268, 240, 123);
        self.control(
            "BUTTON",
            "跟随复位",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            624,
            264,
            110,
            30,
            132,
        );
        self.control("STATIC", "水平 · 左右", 0, 24, 314, 240, 24, 0);
        self.control("STATIC", "垂直 · 上下", 0, 400, 314, 240, 24, 0);
        for (col, base) in [(24, 201), (400, 204)] {
            for (row, label) in ["灵敏度", "转动范围", "中心偏移"].iter().enumerate() {
                let y = 356 + row as i32 * 62;
                let id = base + row as i32;
                self.control("STATIC", label, 0, col, y, 160, 22, 0);
                self.control("STATIC", "", SS_RIGHT, col + 235, y, 95, 22, 400 + id);
                let (min, max) = match row {
                    0 => (0, 300),
                    1 => (0, 170),
                    _ => (-60, 60),
                };
                self.slider(id, col, y + 23, 330, min, max);
            }
        }
        self.control("STATIC", "负值偏左，正值偏右", 0, 24, 550, 335, 24, 0);
        self.control("STATIC", "负值抬头，正值低头", 0, 400, 550, 335, 24, 0);

        self.building_page = 2;
        self.radio("使用自定义姿态", 24, 74, 230, 117);
        self.radio("站姿", 300, 74, 110, 135);
        self.radio("坐姿", 425, 74, 110, 136);
        self.control(
            "BUTTON",
            "姿态归零",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            624,
            72,
            110,
            30,
            134,
        );
        self.control(
            "STATIC",
            "站姿和坐姿分别保存；坐姿角度在默认坐姿上调整。",
            0,
            24,
            116,
            710,
            24,
            0,
        );
        for (axis, label) in ["前后旋转 · X", "左右旋转 · Y", "侧向旋转 · Z"]
            .iter()
            .enumerate()
        {
            self.control("STATIC", label, 0, 120 + axis as i32 * 205, 164, 200, 24, 0);
        }
        for (row, name) in ["头部", "身体", "左臂", "右臂", "左腿", "右腿"]
            .iter()
            .enumerate()
        {
            let y = 190 + row as i32 * 43;
            self.control("STATIC", name, 0, 24, y, 90, 24, 0);
            for axis in 0..3 {
                let id = 220 + row as i32 * 3 + axis;
                let x = 112 + axis * 205;
                self.slider(id, x, y - 3, 135, -180, 180);
                self.control("STATIC", "", SS_RIGHT, x + 137, y, 60, 24, id + 400);
            }
        }
        self.control("STATIC", "装饰", 0, 24, 453, 110, 24, 0);
        for (i,label) in ["无", "兔耳", "猫耳", "爱心", "美西螈", "棒棒糖"].iter().enumerate() {
            self.radio(label,150+i as i32*97,449,96,190+i as i32);
        }
        self.control("STATIC", "键盘样式", 0, 24, 526, 110, 24, 0);
        self.radio("简洁", 150, 522, 72, 184);
        self.radio("细节", 226, 522, 72, 185);
        self.radio("立体74键", 302, 522, 102, 196);
        self.control("STATIC", "键盘色号", 0, 410, 526, 80, 24, 0);
        let color = self.control("EDIT", &self.settings.keyboard_color.clone(), WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32, 510, 522, 116, 28, 334);
        SendMessageW(color, EM_SETLIMITTEXT, 7, 0);
        self.control("BUTTON", "✓", BS_PUSHBUTTON as u32 | WS_TABSTOP, 634, 522, 36, 28, 174);
        self.control("BUTTON", "直播采集窗口", BS_PUSHBUTTON as u32 | WS_TABSTOP, 150, 562, 160, 30, 186);
        self.control("BUTTON", "放到后面／移回前面", BS_PUSHBUTTON as u32 | WS_TABSTOP, 326, 562, 210, 30, 187);
        self.check("Lunar 假全屏（F11）", 24, 480, 200, 197);
        self.control("STATIC", "比例", 0, 230, 480, 36, 24, 0);
        let combo = self.control(
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST as u32 | WS_VSCROLL | WS_TABSTOP,
            266,
            478,
            118,
            200,
            250,
        );
        for label in ["自动", "16:9", "16:10", "21:9", "32:9", "4:3", "5:4", "3:2", "自定义"] {
            let text = wide(label);
            SendMessageW(combo, CB_ADDSTRING, 0, text.as_ptr() as isize);
        }
        let aspect_index = match self.settings.lunar_aspect.as_str() {
            "16:9" => 1,
            "16:10" => 2,
            "21:9" => 3,
            "32:9" => 4,
            "4:3" => 5,
            "5:4" => 6,
            "3:2" => 7,
            "custom" => 8,
            _ => 0,
        };
        SendMessageW(combo, CB_SETCURSEL, aspect_index as WPARAM, 0);
        self.control("STATIC", "自定义", 0, 392, 480, 52, 24, 0);
        self.control(
            "EDIT",
            &self.settings.lunar_aspect_w.to_string(),
            WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            446,
            480,
            46,
            26,
            251,
        );
        self.control("STATIC", ":", 0, 494, 480, 10, 24, 0);
        self.control(
            "EDIT",
            &self.settings.lunar_aspect_h.to_string(),
            WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            506,
            480,
            46,
            26,
            252,
        );
        self.control(
            "BUTTON",
            "应用",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            560,
            478,
            60,
            30,
            253,
        );
        self.building_page = 3;
        self.control("STATIC", "界面外观", 0, 24, 78, 220, 24, 0);
        self.control("STATIC", "背景颜色", 0, 24, 116, 110, 24, 0);
        self.control(
            "EDIT",
            &self.settings.panel_bg_color.clone(),
            WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            150,
            112,
            170,
            30,
            254,
        );
        self.control("BUTTON", "选颜色…", BS_PUSHBUTTON as u32 | WS_TABSTOP, 330, 112, 100, 30, 255);
        self.control("STATIC", "背景图片", 0, 24, 162, 110, 24, 0);
        self.control(
            "STATIC",
            &self.settings.panel_bg_image.clone(),
            SS_PATHELLIPSIS,
            150,
            162,
            350,
            24,
            301,
        );
        self.control("BUTTON", "选择图片…", BS_PUSHBUTTON as u32 | WS_TABSTOP, 510, 158, 116, 30, 256);
        self.control("BUTTON", "清除图片", BS_PUSHBUTTON as u32 | WS_TABSTOP, 634, 158, 100, 30, 257);
        self.control("STATIC", "图片透明度", 0, 24, 208, 110, 24, 0);
        self.slider(258, 150, 204, 340, 0, 100);
        self.control("STATIC", "", SS_RIGHT, 500, 208, 70, 24, 700);
        self.control("BUTTON", "恢复默认", BS_PUSHBUTTON as u32 | WS_TABSTOP, 590, 204, 120, 30, 259);
        self.control(
            "STATIC",
            "支持 PNG / JPG。图片按 cover 铺满整个控制台；透明度 0–100 可调。",
            0,
            24,
            256,
            710,
            24,
            0,
        );
        self.building_page = 4;
        self.control("BUTTON", "检查更新", BS_PUSHBUTTON as u32 | WS_TABSTOP, 24, 616, 120, 30, 170);
        self.control("BUTTON", "GitHub", BS_PUSHBUTTON as u32 | WS_TABSTOP, 614, 616, 120, 30, 169);
        self.control(
            "STATIC",
            "使用GPT-6 Astra制作",
            SS_RIGHT,
            490,
            588,
            244,
            24,
            0,
        );
        self.apply_theme();
        self.show_page(self.panel_page);
        self.refresh_panel();
        DragAcceptFiles(self.panel, 1);
        ShowWindow(self.panel, SW_SHOW);
        SetForegroundWindow(self.panel);
    }
    pub(super) unsafe fn show_page(&mut self, page: u8) {
        self.panel_page = page.min(3);
        for &(hwnd, owner) in &self.page_controls {
            ShowWindow(
                hwnd,
                if owner == 4 || owner == self.panel_page {
                    SW_SHOW
                } else {
                    SW_HIDE
                },
            );
        }
        for i in 0..4 {
            SendMessageW(
                self.ctrl(150 + i),
                BM_SETCHECK,
                if i == self.panel_page as i32 {
                    BST_CHECKED as usize
                } else {
                    BST_UNCHECKED as usize
                },
                0,
            );
        }
        if !self.panel.is_null() {
            InvalidateRect(self.panel, null(), 1);
        }
    }
    unsafe fn panel_fit(&self, monitor: HMONITOR, dpi: f32) -> f32 {
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(monitor, &mut info);
        dpi.min((info.rcWork.right - info.rcWork.left - 32) as f32 / 780.)
            .min((info.rcWork.bottom - info.rcWork.top - 64) as f32 / 670.)
    }
    unsafe fn panel_dpi(&mut self, hwnd: HWND, w: WPARAM, l: LPARAM) {
        let p = *(l as *const RECT);
        let dpi = (w & 0xffff) as f32 / 96.;
        let monitor = MonitorFromRect(&p, MONITOR_DEFAULTTONEAREST);
        let d = self.panel_fit(monitor, dpi);
        self.panel_scale = d;
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: (760. * d) as i32,
            bottom: (660. * d) as i32,
        };
        AdjustWindowRectExForDpi(
            &mut rect,
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            0,
            0,
            (dpi * 96.) as u32,
        );
        SetWindowPos(
            hwnd,
            null_mut(),
            p.left,
            p.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        let font = CreateFontW(
            (-16. * d) as i32,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            CLEARTYPE_QUALITY as u32,
            DEFAULT_PITCH as u32,
            wide("Microsoft YaHei UI").as_ptr(),
        );
        for &(h, [x, y, ww, hh]) in &self.layout {
            SendMessageW(h, WM_SETFONT, font as usize, 1);
            SetWindowPos(
                h,
                null_mut(),
                (x as f32 * d) as i32,
                (y as f32 * d) as i32,
                (ww as f32 * d) as i32,
                (hh as f32 * d) as i32,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        DeleteObject(self.font);
        self.font = font;
        InvalidateRect(hwnd, null(), 1);
    }
    pub(super) unsafe fn github_icon(&mut self) {
        let size = (18. * self.panel_scale).round() as i32;
        let icon = LoadImageW(
            GetModuleHandleW(null()),
            (if self.panel_dark {3usize}else{2usize}) as *const u16,
            IMAGE_ICON,
            size,
            size,
            0,
        );
        if icon.is_null() {
            return;
        }
        let images = ImageList_Create(size, size, ILC_COLOR32, 1, 0);
        if images == 0 {
            DestroyIcon(icon);
            return;
        }
        ImageList_ReplaceIcon(images, -1, icon);
        DestroyIcon(icon);
        let margin = (8. * self.panel_scale).round() as i32;
        let data = BUTTON_IMAGELIST {
            himl: images,
            margin: RECT {
                left: margin,
                top: 0,
                right: margin,
                bottom: 0,
            },
            uAlign: BUTTON_IMAGELIST_ALIGN_LEFT,
        };
        SendMessageW(
            self.ctrl(169),
            BCM_SETIMAGELIST,
            0,
            &data as *const _ as isize,
        );
        if self.github_images != 0 {
            ImageList_Destroy(self.github_images);
        }
        self.github_images = images;
    }
    unsafe fn radio(&mut self, text: &str, x: i32, y: i32, w: i32, id: i32) {
        self.control(
            "BUTTON",
            text,
            BS_RADIOBUTTON as u32 | WS_TABSTOP,
            x,
            y,
            w,
            28,
            id,
        );
    }
    unsafe fn check(&mut self, text: &str, x: i32, y: i32, w: i32, id: i32) {
        self.control(
            "BUTTON",
            text,
            BS_CHECKBOX as u32 | WS_TABSTOP,
            x,
            y,
            w,
            28,
            id,
        );
    }
    unsafe fn slider(&mut self, id: i32, x: i32, y: i32, w: i32, min: i32, max: i32) {
        let h = self.control(
            "msctls_trackbar32",
            "",
            TBS_HORZ
                | (if id == 207 {
                    TBS_AUTOTICKS
                } else {
                    TBS_NOTICKS
                })
                | WS_TABSTOP,
            x,
            y,
            w,
            29,
            id,
        );
        SendMessageW(h, TBM_SETRANGEMIN, 0, min as isize);
        SendMessageW(h, TBM_SETRANGEMAX, 1, max as isize);
        SendMessageW(h, TBM_SETPAGESIZE, 0, if id == 207 { 1 } else { 5 });
    }
    pub(super) fn ctrl(&self, id: i32) -> HWND {
        self.controls
            .iter()
            .find(|p| p.0 == id)
            .map(|p| p.1)
            .unwrap_or(null_mut())
    }
    pub(super) unsafe fn refresh_panel(&mut self) {
        SendMessageW(self.ctrl(184), BM_SETCHECK, if self.settings.keyboard_style == "simple" { BST_CHECKED as usize } else { BST_UNCHECKED as usize }, 0);
        SendMessageW(self.ctrl(185), BM_SETCHECK, if self.settings.keyboard_style == "detailed" { BST_CHECKED as usize } else { BST_UNCHECKED as usize }, 0);
        SendMessageW(self.ctrl(196), BM_SETCHECK, if self.settings.keyboard_style == "mechanical" { BST_CHECKED as usize } else { BST_UNCHECKED as usize }, 0);
        if self.panel.is_null() {
            return;
        }
        EnableWindow(self.ctrl(104), if self.download.is_some() { 0 } else { 1 });
        SetWindowTextW(
            self.ctrl(104),
            wide(if self.download.is_some() {
                "获取中…"
            } else {
                "获取皮肤"
            })
            .as_ptr(),
        );
        SetWindowTextW(self.ctrl(333), wide(&self.online_notice).as_ptr());
        for (id, checked) in [
            (110, self.settings.posture == "standing"),
            (111, self.settings.posture == "sitting"),
            (116, self.settings.posture == "custom"),
            (117, self.settings.posture == "custom"),
            (135, self.settings.custom_base == "standing"),
            (136, self.settings.custom_base == "sitting"),
            (118, self.settings.main_hand == "right"),
            (119, self.settings.main_hand == "left"),
            (112, self.settings.typing_mode == "precise"),
            (113, self.settings.typing_mode == "alternating"),
            (114, self.settings.arm_model == "classic"),
            (115, self.settings.arm_model == "slim"),
            (120, self.settings.always_on_top),
            (197, self.settings.lunar_fullscreen),
            (121, self.settings.click_through),
            (122, self.settings.keyboard_enabled),
            (137, self.settings.hyp_quick_chat),
            (123, self.settings.track_mouse),
            (124, self.settings.outer_layer),
            (139, self.settings.chibi),
            (163, self.settings.da_blink),
            (164, self.settings.da_dance),
            (165, self.settings.main_hand == "mapped"),
            (166, self.settings.main_hand == "reverse"),
            (167, self.settings.typing_letters),
            (171, self.settings.music_notes),
            (172, self.settings.tease_enabled),
            (173, self.settings.breathing_animation),
            (182, self.settings.pat_enabled),
            (175, self.settings.occasional_stretch),
            (176, self.settings.occasional_tilt),
            (177, self.settings.occasional_sleepy),
            (183, self.settings.lock_double_click),
            (160, self.settings.autostart),
        ] {
            SendMessageW(
                self.ctrl(id),
                BM_SETCHECK,
                if checked {
                    BST_CHECKED as usize
                } else {
                    BST_UNCHECKED as usize
                },
                0,
            );
        }
        EnableWindow(self.ctrl(163), 1);
        for (id,checked) in [(189,self.settings.wine),(190,self.settings.decoration=="none"),(191,self.settings.decoration=="rabbit"),(192,self.settings.decoration=="cat"),(193,self.settings.decoration=="heart"),(194,self.settings.decoration=="axolotl"),(195,self.settings.decoration=="lollipop")] {
            SendMessageW(self.ctrl(id),BM_SETCHECK,if checked {BST_CHECKED as usize}else{0},0);
        }
        EnableWindow(self.ctrl(212), if self.settings.chibi { 1 } else { 0 });
        SetWindowTextW(self.ctrl(300), wide(&self.settings.skin_name).as_ptr());
        SetWindowTextW(self.ctrl(254), wide(&self.settings.panel_bg_color).as_ptr());
        SetWindowTextW(
            self.ctrl(301),
            wide(if self.settings.panel_bg_image.is_empty() {
                "未选择图片"
            } else {
                &self.settings.panel_bg_image
            })
            .as_ptr(),
        );
        SendMessageW(
            self.ctrl(258),
            TBM_SETPOS,
            1,
            self.settings.panel_bg_opacity.min(100) as isize,
        );
        SetWindowTextW(
            self.ctrl(700),
            wide(&format!("{}%", self.settings.panel_bg_opacity.min(100))).as_ptr(),
        );
        let values = [
            (self.settings.scale * 100.).round() as i32,
            self.settings.head_sensitivity_x as i32,
            (self.settings.head_range_x * 2.).round() as i32,
            self.settings.head_center_x as i32,
            self.settings.head_sensitivity_y as i32,
            (self.settings.head_range_y * 2.).round() as i32,
            self.settings.head_center_y as i32,
            self.settings.typing_squash.round() as i32,
            self.settings.chibi_body_scale.round() as i32,
            self.settings.pat_volume as i32,
        ];
        for (i, &id) in SLIDER_IDS.iter().enumerate() {
            SendMessageW(self.ctrl(id), TBM_SETPOS, 1, values[i] as isize);
            let text = match id {
                200 | 201 | 204 | 211 | 212 | 213 => format!("{}%", values[i]),
                202 | 205 => format!("±{}°", values[i] as f32 / 2.),
                207 => format!("{} FPS", self.settings.fps),
                _ => format!("{:+}°", values[i]),
            };
            SetWindowTextW(
                self.ctrl(if id == 200 { 310 } else { 400 + id }),
                wide(&text).as_ptr(),
            );
        }
        for axis in 0..3 {
            let value = self.settings.model_rotation[axis] as i32;
            SendMessageW(self.ctrl(208 + axis as i32), TBM_SETPOS, 1, value as isize);
            SetWindowTextW(
                self.ctrl(608 + axis as i32),
                wide(&format!("{value:+}°")).as_ptr(),
            );
        }
        for row in 0..6 {
            for axis in 0..3 {
                let id = 220 + row as i32 * 3 + axis as i32;
                let value = self.settings.active_custom_pose().row(row)[axis] as i32;
                SendMessageW(self.ctrl(id), TBM_SETPOS, 1, value as isize);
                SetWindowTextW(self.ctrl(id + 400), wide(&format!("{value:+}°")).as_ptr());
            }
        }
        SetWindowTextW(self.status, wide(&self.notice).as_ptr());
    }
    unsafe fn slide(&mut self, hwnd: HWND, tracking: bool) {
        let id = GetDlgCtrlID(hwnd);
        let value = SendMessageW(hwnd, TBM_GETPOS, 0, 0) as f32;
        match id {
            200 => {
                self.settings.scale = value / 100.;
                self.resize_pet();
            }
            201 => self.settings.head_sensitivity_x = value,
            202 => self.settings.head_range_x = value / 2.,
            203 => self.settings.head_center_x = value,
            204 => self.settings.head_sensitivity_y = value,
            205 => self.settings.head_range_y = value / 2.,
            206 => self.settings.head_center_y = value,
            207 => {
                self.settings.fps = config::FPS_OPTIONS[(value as usize).min(6)];
                self.next_draw = self.start.elapsed().as_secs_f64();
            }
            208..=210 => self.settings.model_rotation[(id - 208) as usize] = value,
            211 => self.settings.typing_squash = value,
            212 => self.settings.chibi_body_scale = value,
            213 => self.settings.pat_volume = value.clamp(0., 100.) as u32,
            258 => {
                self.settings.panel_bg_opacity = value.clamp(0., 100.) as u32;
                self.panel_bg_cache = None;
            }
            220..=237 => {
                self.settings
                    .active_custom_pose_mut()
                    .row_mut((id - 220) as usize / 3)[(id - 220) as usize % 3] = value;
                if self.settings.posture != "custom" {
                    self.reset_keys();
                    self.pose.reset_swing();
                    self.settings.posture = "custom".into();
                    self.pose.sit = if self.settings.is_sitting() { 1. } else { 0. };
                }
            }
            _ => return,
        }
        self.settings.clean();
        self.wake();
        let text = match id {
            200 | 201 | 204 | 211 | 212 | 213 | 258 => format!("{}%", value as i32),
            202 | 205 => format!("±{}°", value / 2.),
            207 => format!("{} FPS", self.settings.fps),
            _ => format!("{:+}°", value as i32),
        };
        SetWindowTextW(
            self.ctrl(if id == 200 {
                310
            } else if id == 258 {
                700
            } else {
                id + 400
            }),
            wide(&text).as_ptr(),
        );
        if id == 258 && !self.panel.is_null() {
            InvalidateRect(self.panel, null(), 1);
        }
        if tracking {
            if !self.slider_pending {
                SetWindowTextW(self.status, wide("调整中，松手保存").as_ptr());
            }
            self.slider_pending = true;
        } else {
            self.save();
            self.refresh_panel();
        }
    }
    pub(super) unsafe fn fetch_skin(&mut self) {
        if self.download.is_some() {
            return;
        }
        let mut text = [0u16; 64];
        let len = GetWindowTextW(self.ctrl(330), text.as_mut_ptr(), 64);
        let id = String::from_utf16_lossy(&text[..len as usize])
            .trim()
            .to_owned();
        if let Err(e) = online::identity(&id) {
            self.online_notice = e;
            self.refresh_panel();
            return;
        }
        self.online_id = id.clone();
        self.online_notice = "正在连接官方皮肤服务…".into();
        let (tx, rx) = std::sync::mpsc::channel();
        self.download = Some(rx);
        match std::thread::Builder::new()
            .name("skin-download".into())
            .spawn(move || {
                let _ = tx.send(online::fetch(&id));
            }) {
            Ok(_) => {}
            Err(e) => {
                self.download = None;
                self.online_notice = format!("无法开始下载：{e}");
            }
        }
        self.refresh_panel();
    }
    pub(super) unsafe fn poll_download(&mut self) {
        let result = match self.download.as_ref().map(|rx| rx.try_recv()) {
            Some(Ok(result)) => result,
            Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
                Err("下载已中断，请重试。".into())
            }
            _ => return,
        };
        self.download = None;
        match result {
            Ok(result) => {
                let dest = self.store.dir.join("skin.png");
                if let Err(e) = config::atomic(&dest, &result.bytes) {
                    self.online_notice = format!("皮肤保存失败：{e}");
                    self.refresh_panel();
                    return;
                }
                self.skin = result.skin;
                self.settings.cape_choice = "account".into();
                self.settings.cape_path.clear();
                self.cape = None;
                self.settings.skin_path = dest.to_string_lossy().into_owned();
                // 正版披风：拿到就存成 cape.png，没有就清掉旧披风。
                let mut cape_notice = String::new();
                match result.cape {
                    Some(bytes) => {
                        let cape_dest = self.store.dir.join("cape.png");
                        if let Ok(cape) = Cape::load(&bytes) {
                            if config::atomic(&cape_dest, &bytes).is_ok() {
                                self.settings.cape_path = cape_dest.to_string_lossy().into_owned();
                                self.cape = Some(cape);
                                cape_notice = "，含披风".into();
                            }
                        }
                    }
                    None => {
                        self.settings.cape_path.clear();
                        self.cape = None;
                        cape_notice = "，该账号没有披风".into();
                    }
                }
                self.settings.skin_name = format!("{} · 正版皮肤", result.name);
                self.settings.arm_model = if result.slim && !self.skin.legacy {
                    "slim"
                } else {
                    "classic"
                }
                .into();
                self.settings.detected_arm_model = Some(self.settings.arm_model.clone());
                self.changed();
                self.online_notice =
                    format!("已获取 {} 的皮肤{cape_notice}，已自动识别手臂类型。", result.name);
            }
            Err(e) => self.online_notice = e,
        }
        self.refresh_panel();
    }
    pub(super) unsafe fn choose_skin(&mut self) {
        let mut buffer = [0u16; 32768];
        let filter = wide("Minecraft PNG 皮肤\0*.png\0\0");
        let mut data: OPENFILENAMEW = std::mem::zeroed();
        data.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        data.hwndOwner = if self.panel.is_null() {
            self.hwnd
        } else {
            self.panel
        };
        data.lpstrFilter = filter.as_ptr();
        data.lpstrFile = buffer.as_mut_ptr();
        data.nMaxFile = buffer.len() as u32;
        let title = wide("选择 Minecraft 皮肤");
        data.lpstrTitle = title.as_ptr();
        data.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        if GetOpenFileNameW(&mut data) != 0 {
            let len = buffer.iter().position(|&c| c == 0).unwrap();
            self.import(PathBuf::from(String::from_utf16_lossy(&buffer[..len])));
        }
    }
    pub(super) unsafe fn choose_background_image(&mut self) {
        let mut buffer = [0u16; 32768];
        let filter = wide("图片 (*.png;*.jpg;*.jpeg)\0*.png;*.jpg;*.jpeg\0所有文件 (*.*)\0*.*\0\0");
        let mut data: OPENFILENAMEW = std::mem::zeroed();
        data.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        data.hwndOwner = if self.panel.is_null() { self.hwnd } else { self.panel };
        data.lpstrFilter = filter.as_ptr();
        data.lpstrFile = buffer.as_mut_ptr();
        data.nMaxFile = buffer.len() as u32;
        let title = wide("选择控制台背景图片");
        data.lpstrTitle = title.as_ptr();
        data.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        if GetOpenFileNameW(&mut data) != 0 {
            let len = buffer.iter().position(|&c| c == 0).unwrap_or(0);
            let path = String::from_utf16_lossy(&buffer[..len]);
            if !path.is_empty() {
                self.settings.panel_bg_image = path;
                self.settings.panel_bg_opacity = self.settings.panel_bg_opacity.max(1);
                self.panel_bg_cache = None;
                self.changed();
                self.apply_theme();
            }
        }
    }
    pub(super) unsafe fn apply_bg_color_text(&mut self) {
        let hwnd = self.ctrl(254);
        if hwnd.is_null() {
            return;
        }
        let mut buf = [0u16; 16];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        let text = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        let t = text.trim();
        if t.len() == 7 && t.starts_with('#') && t[1..].chars().all(|c| c.is_ascii_hexdigit()) {
            self.settings.panel_bg_color = t.to_uppercase();
            self.panel_bg_cache = None;
            self.save();
            InvalidateRect(self.panel, null(), 1);
        }
    }
    pub(super) unsafe fn choose_background_color(&mut self) {
        let s = self.settings.panel_bg_color.trim().trim_start_matches('#');
        let mut rgb = 0x00FFFFFFu32;
        if s.len() == 6 {
            if let (Ok(r), Ok(g), Ok(b)) = (
                u32::from_str_radix(&s[0..2], 16),
                u32::from_str_radix(&s[2..4], 16),
                u32::from_str_radix(&s[4..6], 16),
            ) {
                rgb = r | (g << 8) | (b << 16);
            }
        }
        let mut custom = [0u32; 16];
        let mut data: CHOOSECOLORW = std::mem::zeroed();
        data.lStructSize = std::mem::size_of::<CHOOSECOLORW>() as u32;
        data.hwndOwner = if self.panel.is_null() { self.hwnd } else { self.panel };
        data.rgbResult = rgb;
        data.lpCustColors = custom.as_mut_ptr();
        data.Flags = CC_FULLOPEN | CC_RGBINIT;
        if ChooseColorW(&mut data) != 0 {
            let c = data.rgbResult;
            self.settings.panel_bg_color =
                format!("#{:02X}{:02X}{:02X}", c & 0xff, (c >> 8) & 0xff, (c >> 16) & 0xff);
            self.panel_bg_cache = None;
            self.changed();
            self.apply_theme();
        }
    }
    pub(super) unsafe fn reset_background(&mut self) {
        self.settings.panel_bg_color = "#FFFFFF".into();
        self.settings.panel_bg_image.clear();
        self.settings.panel_bg_opacity = 35;
        self.panel_bg_cache = None;
        self.changed();
        self.apply_theme();
    }
}
pub(super) unsafe fn panel_proc(
    a: &mut App,
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    if let Some(result) = a.background_message(hwnd, msg, w, l) {
        return result;
    }
    if let Some(result) = a.theme_message(hwnd, msg, w, l) {
        return result;
    }
    match msg {
        WM_COMMAND => {
            let id = (w & 0xffff) as u32;
            let notify = ((w >> 16) & 0xffff) as u32;
            if id == 250 && notify == CBN_SELCHANGE as u32 {
                a.aspect_from_combo();
            } else if id == 254 && notify == EN_CHANGE as u32 {
                a.apply_bg_color_text();
            } else if id == 184 || id == 185 || id == 196 {
                if ((w >> 16) & 0xffff) as u32 == BN_CLICKED {
                    a.settings.keyboard_style = match id {
                        185 => "detailed",
                        196 => "mechanical",
                        _ => "simple",
                    }.into();
                    a.changed();
                }
            } else { a.command(id); }
            0
        }
        WM_HSCROLL => {
            if l != 0 {
                a.slide(l as HWND, (w & 0xffff) as u32 == TB_THUMBTRACK);
            }
            0
        }
        WM_DROPFILES => {
            drop_skin(a, w);
            0
        }
        WM_CTLCOLORSTATIC => {
            let dc = w as HDC;
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, 0x00252525);
            GetStockObject(WHITE_BRUSH) as isize
        }
        WM_CTLCOLORBTN => GetStockObject(WHITE_BRUSH) as isize,
        WM_QUERYENDSESSION => {
            a.save();
            1
        }
        WM_ENDSESSION => {
            if w != 0 {
                a.save();
            }
            0
        }
        WM_DPICHANGED => {
            a.panel_dpi(hwnd, w, l);
            0
        }
        WM_CLOSE => {
            a.save();
            DestroyWindow(hwnd);
            // 关闭控制台后如果托盘图标此前没加上，再重试一轮。
            if !a.tray_ok {
                a.tray_retry = 0;
                a.tray_retry_at = 0.;
            }
            0
        }
        WM_DESTROY => {
            a.panel = null_mut();
            a.status = null_mut();
            a.controls.clear();
            a.layout.clear();
            a.page_controls.clear();
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
pub(super) unsafe fn drop_skin(a: &mut App, w: WPARAM) {
    let drop = w as HDROP;
    let len = DragQueryFileW(drop, 0, null_mut(), 0);
    let mut name = vec![0u16; len as usize + 1];
    DragQueryFileW(drop, 0, name.as_mut_ptr(), len + 1);
    DragFinish(drop);
    if len > 0 {
        a.import(PathBuf::from(String::from_utf16_lossy(
            &name[..len as usize],
        )));
    }
}
pub(super) unsafe fn diagnostic_init(a: &mut App) {
    a.show_panel();
    diagnostic_snapshot(a);
}
pub(super) unsafe fn diagnostic_snapshot(a: &mut App) {
    let _ = config::atomic(
        &a.store.dir.join("input-trace.json"),
        serde_json::to_string_pretty(&a.input_trace)
            .unwrap()
            .as_bytes(),
    );
    let _ = config::atomic(
        &a.store.dir.join("appearance.json"),
        serde_json::to_vec(&serde_json::json!({"opacity":a.opacity}))
            .unwrap()
            .as_slice(),
    );
    let controls: Vec<_> = a
        .controls
        .iter()
        .map(|(id, h)| serde_json::json!({"id":id,"hwnd":*h as usize}))
        .collect();
    let data = serde_json::json!({"pid":std::process::id(),"pet":a.hwnd as usize,"panel":a.panel as usize,"controls":controls,"settings":a.settings,"page":a.panel_page,"displayFps":a.display_fps,"renderCount":a.render_count,"musicPlaying":a.pose.music_playing,"interaction":a.pose.interaction_state(),"darkMode":a.panel_dark,"effects":a.pose.effect_counts(),"rasterUs":a.raster_us,"presentUs":a.present_us,"tickGapMaxUs":a.tick_gap_max_us,"tickGapAvgUs":a.tick_gap_sum_us/a.tick_gap_count.max(1),"clicks":a.click_count,"dpi":a.dpi,"head":{"yaw":a.pose.yaw,"pitch":a.pose.pitch,"local":a.pose.head_rotation.to_array()},"sit":a.pose.sit,"crouch":a.pose.crouch,"arms":a.pose.arms.map(|q|q.to_array()),"hook":!a.hook.is_null(),"clickPolling":true,"trayOk":a.tray_ok,"trayError":a.tray_error,"heldKeys":a.pose.held_codes(),"squash":a.pose.squash,"swingProgress":a.pose.swing_progress,"bodyYaw":a.pose.body_yaw,"onlinePending":a.download.is_some(),"onlineNotice":a.online_notice,"bounds":a.frame.bounds,"position":[a.pos.x,a.pos.y],"size":[a.width,a.height]});
    let _ = config::atomic(
        &a.store.dir.join("diagnostic.json"),
        serde_json::to_string_pretty(&data).unwrap().as_bytes(),
    );
    let _ = image::save_buffer(
        a.store.dir.join("pet.png"),
        &a.frame.rgba(),
        a.frame.width as u32,
        a.frame.height as u32,
        image::ColorType::Rgba8,
    );
}
