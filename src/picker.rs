//! 披风选择界面：一排开关 + 20 个披风格子（含「无」）+ 右边一张大预览。
//!
//! 和原版 QuickCapes 的 GUI 一个意思：点哪块就穿哪块，选中项高亮。

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

use mod_api::{
    ClientHost, DrawContext, Flow, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent, ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent,
    ScreenRenderPostEvent, ScreenView, SoundPlay, Text, TouchInputEvent,
};

use crate::capes::{CAPES, CHOICES};
use crate::menu_data::MOD_ID;

struct Hit {
    rect: [f32; 4],
    act: u32,
}

const ACT_TOGGLE: u32 = 1;
const ACT_CLOSE: u32 = 2;
const ACT_KEY: u32 = 3;
/// 10 + i 选中第 i 块披风（0 是「无」）。
const ACT_PICK: u32 = 10;

static HITS: Mutex<Vec<Hit>> = Mutex::new(Vec::new());
static CLOSE_REQ: AtomicU32 = AtomicU32::new(0);
static GUI_SIZE: Mutex<[f32; 2]> = Mutex::new([0.0, 0.0]);

fn lock<T>(m: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn ours(host: &dyn ClientHost, screen: &ScreenView<'_>) -> bool {
    screen.id == "mod" && host.mod_screen() == Some(MOD_ID)
}

fn click(host: &dyn ClientHost) {
    let _ = host.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click"), 0);
}

fn inside(r: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] <= r[0] + r[2] && p[1] >= r[1] && p[1] <= r[1] + r[3]
}

pub fn screen_render(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    if !ours(host, event.screen) {
        return;
    }
    let draw = &mut *event.draw;
    let size = draw.size();
    *lock(&GUI_SIZE) = size;
    if size[0] < 80.0 || size[1] < 60.0 {
        return;
    }
    let current = host.setting_choice("cape").unwrap_or(1) as usize;
    let enabled = host.setting_bool("enabled").unwrap_or(true);

    let cols = 4usize;
    let rows = (CHOICES.len() + cols - 1) / cols;
    let cell_h = 20.0;
    let w = (size[0] - 24.0).min(360.0).max(200.0);
    let preview = 54.0;
    let grid_w = w - 24.0 - preview - 8.0;
    let cell_w = ((grid_w - 4.0 * (cols as f32 - 1.0)) / cols as f32).max(38.0);
    let h = 46.0 + rows as f32 * (cell_h + 4.0) + 30.0;
    let x = ((size[0] - w) * 0.5).floor();
    let y = ((size[1] - h) * 0.5).floor().max(2.0);

    draw.fill([x, y, w, h], 0xF0101010);
    draw.fill([x, y, w, 1.0], 0xFF505050);
    draw.fill([x, y + h - 1.0, w, 1.0], 0xFF505050);
    draw.fill([x, y, 1.0, h], 0xFF505050);
    draw.fill([x + w - 1.0, y, 1.0, h], 0xFF505050);

    draw.text("自定披风", [x + 8.0, y + 7.0], 0xFFFFFFFF, true);
    let mut hits = lock(&HITS);
    hits.clear();

    // 启用开关
    let tog = [x + w - 8.0 - 46.0, y + 4.0, 46.0, 18.0];
    let label = Text::literal(if enabled { "开" } else { "关" });
    let _ = draw.widget_button(tog, &label, true, enabled);
    hits.push(Hit { rect: tog, act: ACT_TOGGLE });

    draw.fill([x + 8.0, y + 26.0, w - 16.0, 1.0], 0xFF404040);

    for (i, name) in CHOICES.iter().enumerate() {
        let col = i % cols;
        let row = i / cols;
        let rect = [
            x + 8.0 + col as f32 * (cell_w + 4.0),
            y + 32.0 + row as f32 * (cell_h + 4.0),
            cell_w,
            cell_h,
        ];
        let _ = draw.widget_button(rect, &Text::literal(*name), true, i == current);
        hits.push(Hit { rect, act: ACT_PICK + i as u32 });
    }

    // 右侧预览：当前披风撑大画一张
    let px = x + w - 8.0 - preview;
    let py = y + 32.0;
    draw.fill([px, py, preview, preview], 0x40000000);
    let sprite = if current == 0 {
        None
    } else {
        CAPES.get(current - 1).map(|c| c.sprite)
    };
    match sprite {
        Some(name) => {
            let dst = [px + 2.0, py + 2.0, 10.0 * 4.5, 16.0 * 4.5];
            let _ = draw.sprite(name, [0.0, 0.0, 10.0, 16.0], dst, None);
        }
        None => draw.text("无", [px + preview * 0.4, py + preview * 0.45], 0xFF808080, false),
    }
    let label = CHOICES.get(current).copied().unwrap_or("无");
    let tw = draw.text_width(label);
    draw.text(label, [px + (preview - tw) * 0.5, py + preview + 2.0], 0xFFE8E8E8, false);

    let close = [x + w - 8.0 - 56.0, y + h - 26.0, 56.0, 20.0];
    let _ = draw.widget_button(close, &Text::literal("关闭"), true, false);
    hits.push(Hit { rect: close, act: ACT_CLOSE });

    // 菜单按键：点一下换下一个键（右键往回换）
    let key_rect = [close[0] - 6.0 - 104.0, close[1], 104.0, 20.0];
    let cur = crate::hotkey::index(host);
    let key_label = crate::hotkey::KEYS.get(cur).map(|k| k.1).unwrap_or("-");
    let _ = draw.widget_button(key_rect, &Text::literal(key_label), true, false);
    hits.push(Hit { rect: key_rect, act: ACT_KEY });

    let hint = format!("共 {} 款 · 右键可回退", CAPES.len());
    draw.text(&hint, [x + 8.0, y + h - 20.0], 0xFF808080, false);
}

fn tap(host: &dyn ClientHost, act: u32) -> bool {
    match act {
        ACT_CLOSE => {
            CLOSE_REQ.store(1, Ordering::Relaxed);
            true
        }
        ACT_TOGGLE => {
            let on = host.setting_bool("enabled").unwrap_or(true);
            host.set_setting(MOD_ID, "enabled", if on { "false" } else { "true" });
            true
        }
        ACT_KEY => {
            crate::hotkey::cycle(host, false);
            true
        }
        a if a >= ACT_PICK => {
            let idx = a - ACT_PICK;
            if (idx as usize) < CHOICES.len() {
                host.set_setting(MOD_ID, "cape", &idx.to_string());
            }
            true
        }
        _ => false,
    }
}

fn find_hit(p: [f32; 2]) -> Option<u32> {
    let hits = lock(&HITS);
    hits.iter().find(|h| inside(h.rect, p)).map(|h| h.act)
}

pub fn screen_press(host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    if !ours(host, event.screen) {
        return Flow::Continue;
    }
    let Some(act) = find_hit(event.screen.mouse) else {
        return Flow::Cancel;
    };
    if event.button == 1 {
        // 右键：菜单按键往回换
        if act == ACT_KEY {
            click(host);
            crate::hotkey::cycle(host, true);
        }
        return Flow::Cancel;
    }
    if event.button != 0 {
        return Flow::Continue;
    }
    click(host);
    let _ = tap(host, act);
    Flow::Cancel
}

pub fn screen_drag(_host: &dyn ClientHost, _event: &mut ScreenMouseDraggedPreEvent<'_>) -> Flow {
    Flow::Continue
}

pub fn screen_release(_host: &dyn ClientHost, _event: &mut ScreenMouseButtonReleasedPreEvent<'_>) -> Flow {
    Flow::Continue
}

pub fn screen_scroll(_host: &dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
    if ours(_host, event.screen) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

pub fn touch(host: &mut dyn ClientHost, event: &mut TouchInputEvent) -> Flow {
    if host.mod_screen() != Some(MOD_ID) {
        return Flow::Continue;
    }
    let size = *lock(&GUI_SIZE);
    let at = [event.point[0] * size[0], event.point[1] * size[1]];
    match event.phase {
        0 => {
            let Some(act) = find_hit(at) else {
                return Flow::Continue;
            };
            click(host);
            let _ = tap(host, act);
            Flow::Cancel
        }
        _ => Flow::Continue,
    }
}

pub fn tick(host: &mut dyn ClientHost) {
    if CLOSE_REQ.swap(0, Ordering::Relaxed) == 1 {
        host.mod_screen_close(MOD_ID);
    }
}

/// 只开不关（固定按键用）。
pub fn open_force(host: &mut dyn ClientHost) {
    if host.mod_screen() == Some(MOD_ID) {
        return;
    }
    if host.mod_screen_open(MOD_ID) {
        lock(&HITS).clear();
    }
}

pub fn open(host: &mut dyn ClientHost) -> Flow {
    if host.mod_screen() == Some(MOD_ID) {
        host.mod_screen_close(MOD_ID);
        return Flow::Cancel;
    }
    if host.mod_screen_open(MOD_ID) {
        lock(&HITS).clear();
        Flow::Cancel
    } else {
        Flow::Continue
    }
}
