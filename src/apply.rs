//! 把选中的披风交给引擎自己的玩家披风渲染管线。
//!
//! 引擎本来就有一套原版披风层（`player#cape` 模型 + 摆动/披风物理），模组只需给
//! 本地玩家的 UUID 换一张 64×32 的披风贴图（`ClientHost::client_set_player_cape`），
//! 第三人称、物品栏里的小人、披风摆动全都由引擎按原版逻辑画，不依赖自定义
//! `EntityRenderLayer`。关闭或选「无」时把披风清掉，恢复账号原本的披风。

use std::sync::Mutex;

use mod_api::ClientHost;

use crate::capes::CAPES;
use crate::menu_data::MOD_ID;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Applied {
    uuid: u128,
    /// 0 = 无披风（已清除），其余为 `CAPES` 下标 + 1。
    cape: usize,
}

/// 上次成功套用的状态；`None` = 还没套过 / 已离开世界。
static APPLIED: Mutex<Option<Applied>> = Mutex::new(None);

/// 每 tick 调一次：只有本地玩家、选中披风变化、或重新进入世界时才真正调宿主。
pub fn refresh(host: &mut dyn ClientHost) {
    if !host.on(MOD_ID) {
        return;
    }
    let Some(local) = host.local_player() else {
        // 不在世界里（标题画面、刚退出）：清掉记录，下次进世界重新套用。
        *APPLIED.lock().unwrap_or_else(|e| e.into_inner()) = None;
        return;
    };
    let uuid = local.uuid();
    let enabled = host.setting_bool("enabled").unwrap_or(true);
    let choice = host.setting_choice("cape").unwrap_or(1);
    let desired = if !enabled || choice == 0 {
        0
    } else {
        (choice as usize).min(CAPES.len())
    };

    let mut applied = APPLIED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(a) = *applied {
        if a.uuid == uuid && a.cape == desired {
            return;
        }
    }
    let ok = if desired == 0 {
        host.client_clear_player_cape(uuid)
    } else {
        host.client_set_player_cape(uuid, CAPES[desired - 1].rgba)
    };
    if ok {
        *applied = Some(Applied { uuid, cape: desired });
    }
}