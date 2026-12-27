//! 菜单按键：默认跟着原版的按键设置走（`register_key_mapping` 注册的 `menu` 键位，
//! 在 设置 > 控制 > 按键绑定 里能看到也能改），也可以在模组菜单里直接挑一个固定按键 ——
//! 挑了之后就用这个键，不再看按键设置。

use mod_api::{ClientHost, InputKeyEvent, KeyAction};

use crate::menu_data::MOD_ID;

/// 存固定按键的设置项（choice，索引进 [`KEYS`]）。
pub const SETTING: &str = "menukey";

/// （引擎按键名, 显示名）；第一项是「跟随按键设置」。
pub const KEYS: &[(&str, &str)] = &[
    ("", "跟随按键设置"),
    ("key.keyboard.right.shift", "右 Shift"),
    ("key.keyboard.left.shift", "左 Shift"),
    ("key.keyboard.right.control", "右 Ctrl"),
    ("key.keyboard.left.control", "左 Ctrl"),
    ("key.keyboard.right.alt", "右 Alt"),
    ("key.keyboard.left.alt", "左 Alt"),
    ("key.keyboard.right.bracket", "] 右方括号"),
    ("key.keyboard.left.bracket", "[ 左方括号"),
    ("key.keyboard.backslash", "\\ 反斜杠"),
    ("key.keyboard.grave.accent", "` 波浪键"),
    ("key.keyboard.apostrophe", "' 单引号"),
    ("key.keyboard.semicolon", "; 分号"),
    ("key.keyboard.comma", ", 逗号"),
    ("key.keyboard.period", ". 句号"),
    ("key.keyboard.slash", "/ 斜杠"),
    ("key.keyboard.equal", "= 等号"),
    ("key.keyboard.minus", "- 减号"),
    ("key.keyboard.tab", "Tab"),
    ("key.keyboard.caps.lock", "CapsLock"),
    ("key.keyboard.space", "空格"),
    ("key.keyboard.insert", "Insert"),
    ("key.keyboard.delete", "Delete"),
    ("key.keyboard.home", "Home"),
    ("key.keyboard.end", "End"),
    ("key.keyboard.page.up", "PageUp"),
    ("key.keyboard.page.down", "PageDown"),
    ("key.keyboard.f1", "F1"),
    ("key.keyboard.f2", "F2"),
    ("key.keyboard.f3", "F3"),
    ("key.keyboard.f4", "F4"),
    ("key.keyboard.f5", "F5"),
    ("key.keyboard.f6", "F6"),
    ("key.keyboard.f7", "F7"),
    ("key.keyboard.f8", "F8"),
    ("key.keyboard.f9", "F9"),
    ("key.keyboard.f10", "F10"),
    ("key.keyboard.f11", "F11"),
    ("key.keyboard.f12", "F12"),
    ("key.keyboard.0", "数字 0"),
    ("key.keyboard.1", "数字 1"),
    ("key.keyboard.2", "数字 2"),
    ("key.keyboard.3", "数字 3"),
    ("key.keyboard.4", "数字 4"),
    ("key.keyboard.5", "数字 5"),
    ("key.keyboard.6", "数字 6"),
    ("key.keyboard.7", "数字 7"),
    ("key.keyboard.8", "数字 8"),
    ("key.keyboard.9", "数字 9"),
    ("key.keyboard.a", "字母 A"),
    ("key.keyboard.b", "字母 B"),
    ("key.keyboard.c", "字母 C"),
    ("key.keyboard.d", "字母 D"),
    ("key.keyboard.e", "字母 E"),
    ("key.keyboard.f", "字母 F"),
    ("key.keyboard.g", "字母 G"),
    ("key.keyboard.h", "字母 H"),
    ("key.keyboard.i", "字母 I"),
    ("key.keyboard.j", "字母 J"),
    ("key.keyboard.k", "字母 K"),
    ("key.keyboard.l", "字母 L"),
    ("key.keyboard.m", "字母 M"),
    ("key.keyboard.n", "字母 N"),
    ("key.keyboard.o", "字母 O"),
    ("key.keyboard.p", "字母 P"),
    ("key.keyboard.q", "字母 Q"),
    ("key.keyboard.r", "字母 R"),
    ("key.keyboard.s", "字母 S"),
    ("key.keyboard.t", "字母 T"),
    ("key.keyboard.u", "字母 U"),
    ("key.keyboard.v", "字母 V"),
    ("key.keyboard.w", "字母 W"),
    ("key.keyboard.x", "字母 X"),
    ("key.keyboard.y", "字母 Y"),
    ("key.keyboard.z", "字母 Z"),
];

/// 当前选中的索引，越界就落回「跟随按键设置」。
pub fn index(host: &dyn ClientHost) -> usize {
    (host.setting_choice(SETTING).unwrap_or(0) as usize).min(KEYS.len() - 1)
}

/// 玩家固定下来的键；`None` 表示跟随原版按键设置。
pub fn fixed(host: &dyn ClientHost) -> Option<&'static str> {
    let name = KEYS[index(host)].0;
    if name.is_empty() { None } else { Some(name) }
}

/// 菜单里点一下换下一个（`back` 是往回换）。
pub fn cycle(host: &dyn ClientHost, back: bool) {
    let cur = index(host);
    let n = KEYS.len();
    let next = if back { (cur + n - 1) % n } else { (cur + 1) % n };
    host.set_setting(MOD_ID, SETTING, &next.to_string());
}

/// 这一下按键是不是「打开菜单」。
pub fn fires(host: &dyn ClientHost, event: &InputKeyEvent<'_>) -> bool {
    event.action == KeyAction::Press && fixed(host).is_some_and(|k| k == event.key)
}
