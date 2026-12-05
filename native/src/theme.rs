use super::*;
use windows_sys::Win32::System::Registry::*;

const BACK: u32 = 0x00222222;
const FIELD: u32 = 0x00323232;
const TEXT: u32 = 0x00EEEEEE;
const MUTED: u32 = 0x00979797;
const ACCENT: u32 = 0x00EAB97D;

// GitHub Light (Primer) COLORREF values (0x00BBGGRR)
const GH_CANVAS: u32 = 0x00FFFFFF;
const GH_SUBTLE: u32 = 0x00FAF8F6; // #F6F8FA
const GH_BORDER: u32 = 0x00DED7D0; // #D0D7DE
const GH_TEXT: u32 = 0x0028231F;   // #1F2328
const GH_MUTED: u32 = 0x00766D65;  // #656D76
const GH_ACCENT: u32 = 0x00DA6909; // #0969DA

pub(super) unsafe fn system_dark() -> bool {
    let mut value = 1u32;
    let mut len = 4u32;
    RegGetValueW(
        HKEY_CURRENT_USER,
        wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize").as_ptr(),
        wide("AppsUseLightTheme").as_ptr(),
        RRF_RT_REG_DWORD,
        null_mut(),
        &mut value as *mut _ as *mut _,
        &mut len,
    ) == 0
        && value == 0
}
unsafe fn fill(dc: HDC, rect: &RECT, color: u32) {
    SetDCBrushColor(dc, color);
    FillRect(dc, rect, GetStockObject(DC_BRUSH) as HBRUSH);
}
unsafe fn border(dc: HDC, rect: &RECT, color: u32) {
    SetDCBrushColor(dc, color);
    FrameRect(dc, rect, GetStockObject(DC_BRUSH) as HBRUSH);
}
impl App {
    unsafe fn bg_rgb(&self) -> (u8, u8, u8) {
        let s = self.settings.panel_bg_color.trim().trim_start_matches('#');
        if s.len() == 6 {
            if let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&s[0..2], 16),
                u8::from_str_radix(&s[2..4], 16),
                u8::from_str_radix(&s[4..6], 16),
            ) {
                return (r, g, b);
            }
        }
        (255, 255, 255)
    }
    unsafe fn paint_panel_background(&mut self, dc: HDC, rc: RECT) {
        let (r, g, b) = self.bg_rgb();
        let color = (r as u32) | ((g as u32) << 8) | ((b as u32) << 16);
        let w = (rc.right - rc.left).max(1);
        let h = (rc.bottom - rc.top).max(1);
        let header_h = (64. * self.panel_scale).round() as i32;
        let path = self.settings.panel_bg_image.trim().to_string();
        let opacity = self.settings.panel_bg_opacity.min(100);
        if path.is_empty() || opacity == 0 {
            fill(dc, &rc, color);
            let header = RECT { left: rc.left, top: rc.top, right: rc.right, bottom: rc.top + header_h };
            fill(dc, &header, GH_SUBTLE);
            fill(dc, &RECT { left: rc.left, top: rc.top + header_h - 1, right: rc.right, bottom: rc.top + header_h }, GH_BORDER);
            return;
        }
        let mtime = std::fs::metadata(&path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let key = format!("{path}|{mtime}|{w}x{h}|{color}|{opacity}");
        let reuse = self
            .panel_bg_cache
            .as_ref()
            .map(|c| c.0 == key)
            .unwrap_or(false);
        if !reuse {
            let mut buffer = Vec::new();
            if let Ok(bytes) = std::fs::read(&path) {
                if let Ok(img) = image::load_from_memory(&bytes) {
                    let img = img.to_rgba8();
                    let (iw, ih) = img.dimensions();
                    if iw > 0 && ih > 0 {
                        let scale = (w as f32 / iw as f32).max(h as f32 / ih as f32);
                        let nw = ((iw as f32 * scale).ceil() as u32).max(w as u32);
                        let nh = ((ih as f32 * scale).ceil() as u32).max(h as u32);
                        let resized = image::imageops::resize(
                            &img,
                            nw,
                            nh,
                            image::imageops::FilterType::Triangle,
                        );
                        let ox = ((nw as i32 - w) / 2).max(0) as u32;
                        let oy = ((nh as i32 - h) / 2).max(0) as u32;
                        buffer.reserve((w * h * 4) as usize);
                        let a = opacity as f32 / 100.;
                        for y in 0..h as u32 {
                            for x in 0..w as u32 {
                                let p = resized.get_pixel(x + ox, y + oy);
                                let rr = (r as f32 * (1. - a) + p[0] as f32 * a) as u8;
                                let gg = (g as f32 * (1. - a) + p[1] as f32 * a) as u8;
                                let bb = (b as f32 * (1. - a) + p[2] as f32 * a) as u8;
                                buffer.extend_from_slice(&[bb, gg, rr, 255]);
                            }
                        }
                    }
                }
            }
            if buffer.is_empty() {
                fill(dc, &rc, color);
                return;
            }
            self.panel_bg_cache = Some((key, buffer, w, h));
        }
        let Some(cache) = self.panel_bg_cache.as_ref() else { return; };
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = 0;
        StretchDIBits(
            dc,
            0,
            0,
            w,
            h,
            0,
            0,
            w,
            h,
            cache.1.as_ptr() as *const _,
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        let header = RECT { left: 0, top: 0, right: w, bottom: header_h };
        fill(dc, &header, GH_SUBTLE);
        fill(dc, &RECT { left: 0, top: header_h - 1, right: w, bottom: header_h }, GH_BORDER);
    }
    pub(super) unsafe fn background_message(
        &mut self,
        hwnd: HWND,
        msg: u32,
        w: WPARAM,
        l: LPARAM,
    ) -> Option<LRESULT> {
        if self.panel_dark {
            return None;
        }
        match msg {
            WM_ERASEBKGND => {
                let mut rc: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut rc);
                self.paint_panel_background(w as HDC, rc);
                Some(1)
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let dc = w as HDC;
                SetBkMode(dc, TRANSPARENT as i32);
                SetTextColor(dc, if IsWindowEnabled(l as HWND) != 0 { GH_TEXT } else { GH_MUTED });
                let mut class = [0u16; 64];
                let n = GetClassNameW(l as HWND, class.as_mut_ptr(), 64);
                if String::from_utf16_lossy(&class[..n.max(0) as usize]) == "msctls_trackbar32" {
                    return Some(GetStockObject(WHITE_BRUSH) as isize);
                }
                Some(GetStockObject(HOLLOW_BRUSH) as isize)
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                let dc = w as HDC;
                SetBkMode(dc, OPAQUE as i32);
                SetBkColor(dc, GH_SUBTLE);
                SetTextColor(dc, GH_TEXT);
                SetDCBrushColor(dc, GH_SUBTLE);
                Some(GetStockObject(DC_BRUSH) as isize)
            }
            _ => None,
        }
    }
    pub(super) unsafe fn apply_theme(&mut self) {
        self.panel_dark = self.theme_override.unwrap_or(false);
        if self.panel.is_null() {
            return;
        }
        let dark = self.panel_dark as i32;
        windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
            self.panel,
            20,
            &dark as *const _ as *const _,
            4,
        );
        self.github_icon();
        self.refresh_capes();
        RedrawWindow(
            self.panel,
            null(),
            null_mut(),
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
        );
    }
    pub(super) unsafe fn theme_message(
        &mut self,
        hwnd: HWND,
        msg: u32,
        w: WPARAM,
        l: LPARAM,
    ) -> Option<LRESULT> {
        if msg == WM_SETTINGCHANGE || msg == WM_THEMECHANGED {
            self.apply_theme();
            return Some(0);
        }
        if msg == WM_NOTIFY {
            return self.custom_draw(l);
        }
        if !self.panel_dark {
            return None;
        }
        match msg {
            WM_ERASEBKGND => {
                let mut rc: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut rc);
                fill(w as HDC, &rc, BACK);
                Some(1)
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                let dc = w as HDC;
                let color = if msg == WM_CTLCOLOREDIT { FIELD } else { BACK };
                SetTextColor(dc, if IsWindowEnabled(l as HWND) != 0 { TEXT } else { MUTED });
                SetBkColor(dc, color);
                SetBkMode(dc, TRANSPARENT as i32);
                SetDCBrushColor(dc, color);
                Some(GetStockObject(DC_BRUSH) as isize)
            }
            _ => None,
        }
    }
    unsafe fn custom_draw(&self, l: LPARAM) -> Option<LRESULT> {
        if l == 0 {
            return None;
        }
        let hdr = &*(l as *const NMHDR);
        if hdr.code != NM_CUSTOMDRAW {
            return None;
        }
        let draw = &*(l as *const NMCUSTOMDRAW);
        let dc = draw.hdc;
        let hwnd = hdr.hwndFrom;
        let mut class = [0u16; 64];
        let n = GetClassNameW(hwnd, class.as_mut_ptr(), 64);
        let class = String::from_utf16_lossy(&class[..n.max(0) as usize]);
        if class == "msctls_trackbar32" {
            let bg = if self.panel_dark { BACK } else { GH_CANVAS };
            let track = if self.panel_dark { 0x00505050 } else { 0x00ECE6E1 };
            let accent = if self.panel_dark { ACCENT } else { GH_ACCENT };
            if draw.dwDrawStage == CDDS_PREPAINT {
                fill(dc, &draw.rc, bg);
                return Some(CDRF_NOTIFYITEMDRAW as isize);
            }
            if draw.dwDrawStage == CDDS_ITEMPREPAINT {
                let enabled = IsWindowEnabled(hwnd) != 0;
                fill(
                    dc,
                    &draw.rc,
                    if draw.dwItemSpec == TBCD_THUMB as usize {
                        if enabled { accent } else { 0x00999999 }
                    } else {
                        track
                    },
                );
                return Some(CDRF_SKIPDEFAULT as isize);
            }
            return None;
        }
        if !self.panel_dark {
            return None;
        }
        if class != "Button" || draw.dwDrawStage != CDDS_PREPAINT {
            return None;
        }
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let ty = style & BS_TYPEMASK as u32;
        let check = ty == BS_CHECKBOX as u32 || ty == BS_RADIOBUTTON as u32;
        let checked = SendMessageW(hwnd, BM_GETCHECK, 0, 0) == BST_CHECKED as isize;
        let enabled = IsWindowEnabled(hwnd) != 0;
        let push = !check || style & BS_PUSHLIKE as u32 != 0;
        let mut rc = draw.rc;
        fill(dc, &rc, BACK);
        let fg = if enabled { TEXT } else { MUTED };
        if push {
            let bg = if checked || draw.uItemState & CDIS_SELECTED != 0 {
                0x00594432
            } else if draw.uItemState & CDIS_HOT != 0 {
                0x00444444
            } else {
                FIELD
            };
            fill(dc, &rc, bg);
            border(dc, &rc, if checked { ACCENT } else { 0x00606060 });
        } else {
            let size = (13. * self.panel_scale).round() as i32;
            let top = rc.top + (rc.bottom - rc.top - size) / 2;
            let mark = RECT {
                left: rc.left + 2,
                top,
                right: rc.left + 2 + size,
                bottom: top + size,
            };
            let pen = CreatePen(PS_SOLID, 1, if checked { ACCENT } else { MUTED });
            let oldpen = SelectObject(dc, pen);
            SetDCBrushColor(dc, if checked { ACCENT } else { FIELD });
            let oldbrush = SelectObject(dc, GetStockObject(DC_BRUSH));
            if ty == BS_RADIOBUTTON as u32 {
                Ellipse(dc, mark.left, mark.top, mark.right, mark.bottom);
            } else {
                RoundRect(dc, mark.left, mark.top, mark.right, mark.bottom, 4, 4);
            }
            SelectObject(dc, oldbrush);
            SelectObject(dc, oldpen);
            DeleteObject(pen);
            if checked {
                let pad = (size as f32 * 0.30) as i32;
                let inner = RECT {
                    left: mark.left + pad,
                    top: mark.top + pad,
                    right: mark.right - pad,
                    bottom: mark.bottom - pad,
                };
                if ty == BS_RADIOBUTTON as u32 {
                    fill(dc, &inner, BACK);
                } else {
                    let pen = CreatePen(PS_SOLID, (2. * self.panel_scale).round() as i32, BACK);
                    let old = SelectObject(dc, pen);
                    MoveToEx(dc, mark.left + size / 5, top + size / 2, null_mut());
                    LineTo(dc, mark.left + size * 2 / 5, top + size * 3 / 4);
                    LineTo(dc, mark.left + size * 4 / 5, top + size / 4);
                    SelectObject(dc, old);
                    DeleteObject(pen);
                }
            }
            rc.left = mark.right + (5. * self.panel_scale) as i32;
        }
        if hdr.idFrom == 169 && self.github_images != 0 {
            let size = (18. * self.panel_scale).round() as i32;
            ImageList_Draw(
                self.github_images,
                0,
                dc,
                rc.left + (8. * self.panel_scale) as i32,
                rc.top + (rc.bottom - rc.top - size) / 2,
                ILD_TRANSPARENT,
            );
            rc.left += size + (12. * self.panel_scale) as i32;
        }
        let mut text = [0u16; 256];
        let len = GetWindowTextW(hwnd, text.as_mut_ptr(), 256);
        let oldfont = SelectObject(dc, self.font);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, fg);
        DrawTextW(
            dc,
            text.as_ptr(),
            len,
            &mut rc,
            DT_SINGLELINE | DT_VCENTER | if push { DT_CENTER } else { DT_LEFT },
        );
        SelectObject(dc, oldfont);
        if draw.uItemState & CDIS_FOCUS != 0 {
            let mut focus = draw.rc;
            InflateRect(&mut focus, -3, -3);
            DrawFocusRect(dc, &focus);
        }
        Some(CDRF_SKIPDEFAULT as isize)
    }
}
