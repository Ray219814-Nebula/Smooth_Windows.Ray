//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Lang { Auto, En, Pl, Zh });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    Kaggle,
    ScreenTime,
    Wallpaper,
    Tray,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::Kaggle,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

/// The five collections whose members are sorted by their names. Their positions are fixed in the
/// list, so pins stay valid when collections are added after them.
pub const DESK_GROUPS: [&str; 5] = ["开发", "学习", "音乐", "游戏", "常用"];
pub const DESK_FILE: &str = "文件";
/// The most collections one can have, the five above included.
pub const MAX_DESK_GROUPS: usize = 12;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeskPin {
    /// A file path, or an app id from the Start menu.
    pub key: String,
    pub group: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeskGroup {
    pub name: String,
    /// Top-left corner on the desktop, in units of the interface, when moved by hand.
    pub pos: Option<[f32; 2]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeskFile {
    pub name: String,
    pub pos: Option<[f32; 2]>,
}
impl Default for DeskFile {
    fn default() -> Self {
        Self { name: DESK_FILE.into(), pos: None }
    }
}

/// The desktop's collections. They are read from the desktop; pins say where a thing was put by hand.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Desk {
    /// The collections for apps, the five above first, then any the user made.
    pub groups: Vec<DeskGroup>,
    /// The collection for the files that are not shortcuts.
    pub file: DeskFile,
    pub pins: Vec<DeskPin>,
    /// Things that were taken out of the collections and should stay out.
    pub hidden: Vec<String>,
    /// Whether the collections are shown on the desktop at all.
    pub enabled: bool,
    pub expand_on_hover: bool,
    pub double_click_hide: bool,
    /// The Life board can stay visible when the collections are off.
    pub board: bool,
    pub board_clock: bool,
    pub life_collapsed: bool,
    pub clock_width: u8,
    pub life_reminders: bool,
    /// Only animate the picture named in the optional snow-scene.txt.
    pub snow: bool,
    /// Where the board was put by hand: the top-left corner, in interface units.
    pub board_pos: Option<[f32; 2]>,
}
impl Default for Desk {
    fn default() -> Self {
        Self {
            groups: DESK_GROUPS.iter().map(|n| DeskGroup { name: (*n).into(), pos: None }).collect(),
            file: DeskFile::default(),
            pins: vec![],
            hidden: vec![],
            enabled: true,
            expand_on_hover: true,
            double_click_hide: true,
            board: false,
            board_clock: true,
            life_collapsed: false,
            clock_width: 70,
            life_reminders: true,
            snow: true,
            board_pos: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
    pub desk: Desk,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub language: Lang,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    /// Zero lets the bar use all available space.
    pub app_limit: usize,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub kaggle: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: Lang::Auto,
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            // This build has desktop collections the official releases do not have; an official update
            // would replace them. The switch is still in Settings → About for anyone who wants it.
            updates: false,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            app_limit: 4,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), kaggle: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
            desk: section(&t, "desk"),
        };
        c.repair();
        c
    }
    pub fn repair(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        if !matches!(self.bar.app_limit, 0 | 3 | 4 | 6 | 8) {
            self.bar.app_limit = 4;
        }
        if !matches!(self.desk.clock_width, 55 | 70 | 85) {
            self.desk.clock_width = 70;
        }
        if self.desk.board_pos.is_some_and(|p| !p[0].is_finite() || !p[1].is_finite()) {
            self.desk.board_pos = None;
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
        // The five built-in collections are always there; any more come after them.
        while self.desk.groups.len() < DESK_GROUPS.len() {
            let i = self.desk.groups.len();
            self.desk.groups.push(DeskGroup { name: DESK_GROUPS[i].into(), pos: None });
        }
        self.desk.groups.truncate(MAX_DESK_GROUPS);
        for (i, g) in self.desk.groups.iter_mut().enumerate() {
            g.name = g.name.trim().chars().take(16).collect();
            if g.name.is_empty() {
                g.name = if i < DESK_GROUPS.len() { DESK_GROUPS[i].into() } else { "新收纳夹".into() };
            }
            if g.pos.is_some_and(|p| !p[0].is_finite() || !p[1].is_finite()) {
                g.pos = None;
            }
        }
        self.desk.file.name = self.desk.file.name.trim().chars().take(16).collect();
        if self.desk.file.name.is_empty() {
            self.desk.file.name = DESK_FILE.into();
        }
        if self.desk.file.pos.is_some_and(|p| !p[0].is_finite() || !p[1].is_finite()) {
            self.desk.file.pos = None;
        }
        // A pin to a group that is not an app group does nothing; one key twice would fight itself.
        let groups = self.desk.groups.len();
        self.desk.pins.retain(|p| !p.key.is_empty() && p.group < groups);
        let mut seen = std::collections::HashSet::new();
        let mut pins = std::mem::take(&mut self.desk.pins);
        pins.retain(|p| seen.insert(p.key.to_lowercase()));
        self.desk.pins = pins;
        self.desk.hidden.retain(|k| !k.is_empty());
        let mut seen = std::collections::HashSet::new();
        self.desk.hidden.retain(|k| seen.insert(k.to_lowercase()));
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_controls_keep_old_defaults_and_round_trip() {
        let mut c = Config::parse("[desk]\nboard = true\n[bar]\nlabels = false");
        assert!(c.desk.board && c.desk.board_clock && c.desk.snow && c.desk.life_reminders);
        assert!(c.desk.expand_on_hover && c.desk.double_click_hide && !c.bar.labels);
        assert_eq!((c.desk.clock_width, c.bar.app_limit), (70, 4));
        c.desk.snow = false;
        c.desk.enabled = false;
        c.desk.board_clock = false;
        c.desk.life_reminders = false;
        c.desk.expand_on_hover = false;
        c.desk.double_click_hide = false;
        c.desk.clock_width = 85;
        c.bar.app_limit = 0;
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        let bad = Config::parse("[desk]\nboard_pos = [nan, 5.0]\nclock_width = 1\n[bar]\napp_limit = 31");
        assert_eq!((bad.desk.board_pos, bad.desk.clock_width, bad.bar.app_limit), (None, 70, 4));
    }
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn collections_remember_where_things_were_put() {
        let mut c = Config::default();
        c.desk.pins.push(DeskPin { key: r"C:\Users\me\Desktop\Steam.lnk".into(), group: 3 });
        c.desk.pins.push(DeskPin { key: "app:Notepad".into(), group: 4 });
        c.desk.hidden.push(r"C:\Users\me\Desktop\桌面整理.lnk".into());
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        let bad = Config::parse("[desk]\npins = [{ key = \"a\", group = 9 }, { key = \"b\", group = 1 }, { key = \"B\", group = 2 }, { key = \"\", group = 0 }]\nhidden = [\"\", \"c\", \"C\"]");
        assert_eq!(bad.desk.pins, [DeskPin { key: "b".into(), group: 1 }]);
        assert_eq!(bad.desk.hidden, ["c"]);
    }

    #[test]
    fn collections_have_names_and_places() {
        let c = Config::default();
        assert_eq!(c.desk.groups.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), DESK_GROUPS);
        assert!(c.desk.enabled && c.desk.file.name == DESK_FILE);
        let c = Config::parse(
            "[desk]\nenabled = false\ngroups = [{name='开发'},{name='学习'},{name='音乐'},{name='游戏'},{name='常用'},{name='工作', pos=[100.0, 20.0]}]\npins = [{key='app:x', group=5}]\n",
        );
        assert_eq!(c.desk.groups.len(), 6);
        assert_eq!((c.desk.groups[5].name.as_str(), c.desk.groups[5].pos), ("工作", Some([100.0, 20.0])));
        assert_eq!(c.desk.pins[0].group, 5);
        assert!(!c.desk.enabled && c.desk.file.name == DESK_FILE);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        let mut many = Config::default();
        for i in 0..20 {
            many.desk.groups.push(DeskGroup { name: format!("G{i}"), pos: None });
        }
        many.desk.pins.push(DeskPin { key: "x".into(), group: 15 });
        many.repair();
        assert_eq!(many.desk.groups.len(), MAX_DESK_GROUPS);
        assert!(many.desk.pins.is_empty(), "pins to a collection that was cut away are gone");
        let fixed = Config::parse("[desk]\ngroups = [{name='  '},{name=''},{name='音乐'},{name=''},{name=''},{name=''}]");
        assert_eq!(fixed.desk.groups[0].name, "开发");
        assert_eq!(fixed.desk.groups[3].name, "游戏");
        assert_eq!(fixed.desk.groups[5].name, "新收纳夹");
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
