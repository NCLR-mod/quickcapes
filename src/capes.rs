//! 披风清单：名字、界面上的显示名、运行时贴图 id、PNG 字节和交给引擎的 64×32 RGBA。
//!
//! `png` 是 16×16 的菜单预览缩略图（披风画面占左上 10×16），只给选择界面用。
//! `rgba`（`sprites_rgba/<key>.bin`）是原 jar 里 64×32 的整张原版披风贴图（高清版缩到 64×32），
//! 布局与 vanilla 披风网完全一致，供 `client_set_player_cape` 给引擎的标准披风层使用；
//! 引擎披风外侧面采样落在纹理 x∈[1,11)、y∈[1,17)，必须用整张原图而不是缩略图。

pub struct Cape {
    pub key: &'static str,
    pub label: &'static str,
    pub sprite: &'static str,
    pub png: &'static [u8],
    pub rgba: &'static [u8],
}

macro_rules! cape {
    ($key:literal, $label:literal) => {
        Cape {
            key: $key,
            label: $label,
            sprite: concat!("quickcapes:block/capes/", $key),
            png: include_bytes!(concat!("../sprites/", $key, ".png")),
            rgba: include_bytes!(concat!("../sprites_rgba/", $key, ".bin")),
        }
    };
}

pub const CAPES: &[Cape] = &[
    cape!("mojang_classic", "Mojang 经典"),
    cape!("mojang", "Mojang"),
    cape!("minecon_2011", "MineCon 2011"),
    cape!("minecon_2012", "MineCon 2012"),
    cape!("minecon_2013", "MineCon 2013"),
    cape!("minecon_2015", "MineCon 2015"),
    cape!("minecon_2016", "MineCon 2016"),
    cape!("cobalt", "Cobalt"),
    cape!("scrolls", "Scrolls"),
    cape!("realms", "Realms"),
    cape!("mojira", "Mojira"),
    cape!("translator", "译者"),
    cape!("prismarine", "海晶石"),
    cape!("turtle", "海龟"),
    cape!("star", "星星"),
    cape!("spade", "黑桃"),
    cape!("christmas", "圣诞"),
    cape!("new_year", "新年"),
    cape!("snowman", "雪人"),
];

/// 设置里那串选项：第一项是「无」。
pub const CHOICES: &[&str] = &[
    "无", "Mojang 经典", "Mojang", "MineCon 2011", "MineCon 2012", "MineCon 2013", "MineCon 2015",
    "MineCon 2016", "Cobalt", "Scrolls", "Realms", "Mojira", "译者", "海晶石", "海龟", "星星",
    "黑桃", "圣诞", "新年", "雪人",
];
