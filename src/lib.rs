//! QuickCapes（自定披风）1.8.9 的 NCLR/Horizon 移植：给玩家挂上模组内置的披风。
//!
//! 原版是 1.8.9 Forge 客户端模组（Aycy），这里保持模组名与 id（`quickcapes`）：
//!   * 19 款官方活动披风（Mojang 经典、MineCon 2011~2016、Cobalt、Scrolls、Realms 等）；
//!   * 挂在本地玩家身上走引擎的标准披风层（第三人称/物品栏预览都会显示）；
//!   * 披风选择界面：**按右 Alt 打开**（键位可在 设置 > 控制 里改），也可以只用设置项。

mod apply;
mod capes;
mod hotkey;
mod menu_data;
mod picker;

use mod_api::{
    ClientHost, ClientTickPreEvent, Flow, Hooks, Identifier, KeyConflictContext, KeyRegistration,
    RegisterRuntimeSpritesEvent, Registrar,
    RegistrationContext, RuntimeSprite, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent, ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent,
    ScreenRenderPostEvent, SettingSpec, TextureAtlas, TouchInputEvent,
};

use menu_data::MOD_ID;

use mod_api::InputKeyEvent;

#[derive(Default)]
pub struct QuickCapes;

#[mod_api::horizon_mod]
impl Hooks for QuickCapes {
    fn register(&self, registrar: &mut dyn Registrar, _cx: &RegistrationContext) {
        registrar.register_key_mapping(
            KeyRegistration::new("menu", "key.keyboard.right.alt")
                .label("打开自定披风选择")
                .category("自定披风")
                .context(KeyConflictContext::InGame),
        );
        let _ = registrar.register_setting(SettingSpec::toggle("enabled", "启用披风", true));
        let _ = registrar.register_setting(SettingSpec::choice(
            "cape",
            "选择披风",
            capes::CHOICES.iter().copied(),
            1,
        ));
        let _ = registrar.register_setting(SettingSpec::choice(
            hotkey::SETTING,
            "菜单按键",
            hotkey::KEYS.iter().map(|k| k.1),
            0,
        ));
    }

    /// 19 张披风贴图交给方块图集（运行时贴图，16×16，随每次资源加载重新提交）。
    fn register_runtime_sprites(
        &self,
        _cx: &RegistrationContext,
        event: &mut RegisterRuntimeSpritesEvent<'_>,
    ) {
        for cape in capes::CAPES {
            let Ok(id) = Identifier::parse(cape.sprite) else {
                continue;
            };
            event.sprites.push(RuntimeSprite {
                atlas: TextureAtlas::Blocks,
                id,
                png: cape.png.to_vec(),
            });
        }
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        // 开着界面（聊天、背包…）时不吃按键，免得打字打一半把菜单弹出来
        if !host.on(MOD_ID) || !host.playing() || host.mod_screen().is_some() || host.screen_title().is_some() {
            return;
        }
        if hotkey::fires(host, event) {
            picker::open_force(host);
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        if !host.on(MOD_ID) {
            return;
        }
        picker::tick(host);
        apply::refresh(host);
        if host.playing() && hotkey::fixed(host).is_none() && host.consume_click(MOD_ID, "menu") {
            picker::open(host);
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.on(MOD_ID) {
            picker::screen_render(host, event);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        picker::screen_press(host, event)
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        picker::screen_drag(host, event)
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        picker::screen_release(host, event)
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        picker::screen_scroll(host, event)
    }

    fn touch_input(&self, host: &mut dyn ClientHost, event: &mut TouchInputEvent) -> Flow {
        picker::touch(host, event)
    }
}
