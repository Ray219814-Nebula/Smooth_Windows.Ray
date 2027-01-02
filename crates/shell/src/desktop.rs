//! Desktop groups share the bar's composition tree and input region.
use crate::state::{Act, IconRef, Menu, What};
use crate::ui::{g, Ctx, Ui};
use smooth_compose::painter::Shared;
use smooth_core::config::{Desk, DeskPin, DESK_FILE, DESK_GROUPS};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::collections::HashSet;
use std::os::windows::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::WindowsAndMessaging::*;

/// The key of an app that does not live on the desktop, such as one from the Start menu.
const APP: &str = "app:";
/// Marks the part of a collection that moving it by the pointer grabs.
pub const DRAG: &str = "desk-drag";
const ROW: f32 = 40.;
const APP_STEP: f32 = 76.;
const FILE_HEADER: f32 = 46.;

pub struct Desktop {
    /// Each app collection, then the file collection last.
    pub items: Vec<Vec<String>>,
    /// The names matching `items`, the file collection last.
    pub names: Vec<String>,
    /// Hand-placed top-left corners, matching `items`; `None` is the default layout.
    pub pos: Vec<Option<[f32; 2]>>,
    /// Whether the collections are shown on the desktop.
    pub enabled: bool,
    board_enabled: bool,
    double_click_hide: bool,
    board_clock: bool,
    life_collapsed: bool,
    /// Where things were put by hand: a file path or an app id, and its group.
    pub pins: Vec<DeskPin>,
    /// Keys taken out of the collections for good.
    pub excluded: Vec<String>,
    pub visible: bool,
    pub alongside: bool,
    pub expanded: Option<usize>,
    pub hidden: bool,
    last: Option<(Instant, i32, i32)>,
    checked: Option<Instant>,
}
impl Default for Desktop {
    fn default() -> Self {
        let mut names: Vec<String> = DESK_GROUPS.iter().map(|n| n.to_string()).collect();
        names.push(DESK_FILE.into());
        let n = names.len();
        Self {
            items: vec![vec![]; n],
            // One more slot, after the file collection, for the board.
            pos: vec![None; n + 1],
            names,
            enabled: true,
            board_enabled: false,
            double_click_hide: true,
            board_clock: true,
            life_collapsed: false,
            pins: vec![],
            excluded: vec![],
            visible: false,
            alongside: false,
            expanded: None,
            hidden: false,
            last: None,
            checked: None,
        }
    }
}

/// The key of a file in a collection.
pub fn key_of_path(path: &str) -> String {
    path.to_string()
}
/// The key of an app from the Start menu.
pub fn key_of_app(id: &str) -> String {
    format!("{APP}{id}")
}
/// The key of an app as the bar and Start know it: a program path, or an app id.
pub fn key_of(id: &str) -> String {
    if id.contains(":\\") || id.starts_with("\\\\") {
        key_of_path(id)
    } else {
        key_of_app(id)
    }
}
/// The id of an app that is not a file on the desktop.
pub fn app_of(key: &str) -> Option<&str> {
    key.strip_prefix(APP).filter(|id| !id.is_empty())
}
/// Whether this is a program or a shortcut to one, and can be put in a collection.
pub fn app_like(path: &str) -> bool {
    let ext = Path::new(path).extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase());
    matches!(ext.as_deref(), Some("lnk" | "url" | "exe" | "appref-ms"))
}
/// The group a key was put in by hand.
pub fn pinned(pins: &[DeskPin], key: &str) -> Option<usize> {
    pins.iter().find(|p| p.key.eq_ignore_ascii_case(key)).map(|p| p.group)
}

/// Which of the five built-in collections a shortcut belongs in by its name. `None` is a file
/// that is not a shortcut, which goes to the file collection.
fn auto_group(path: &Path) -> Option<usize> {
    let ext = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    if !matches!(ext.as_str(), "lnk" | "url") {
        return None;
    }
    let name = path.file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
    let sets: &[&[&str]] = &[&["visual studio", "chatgpt", "codex"], &["obsidian", "wps", "zotero"], &["音乐", "spotify", "fxsound"], &["steam", "加速器"]];
    Some(sets.iter().position(|words| words.iter().any(|s| name.contains(s))).unwrap_or(4))
}

fn class(h: HWND) -> String {
    let mut buf = [0; 96];
    let n = unsafe { GetClassNameW(h, &mut buf) };
    String::from_utf16_lossy(&buf[..n as usize])
}

/// Where everything on the desktop and every pinned app belongs. Files that are not shortcuts
/// stay in the file collection, unless they were put somewhere else by hand or taken out.
/// `groups` is the number of app collections; the file collection follows them.
pub fn organize(files: Vec<String>, pins: &[DeskPin], hidden: &[String], groups: usize) -> Vec<Vec<String>> {
    let groups = groups.max(DESK_GROUPS.len());
    let files_at = groups;
    let mut items: Vec<Vec<String>> = vec![Vec::new(); groups + 1];
    let mut on_desktop = HashSet::new();
    let is_hidden = |key: &str| hidden.iter().any(|k| k.eq_ignore_ascii_case(key));
    for path in files {
        on_desktop.insert(path.to_lowercase());
        if is_hidden(&path) {
            continue;
        }
        let g = pinned(pins, &path).filter(|g| *g < groups).or_else(|| auto_group(Path::new(&path))).unwrap_or(files_at);
        items[g].push(path);
    }
    for pin in pins.iter().filter(|p| p.group < groups && !is_hidden(&p.key)) {
        let absent = !on_desktop.contains(&pin.key.to_lowercase());
        if app_of(&pin.key).is_some() || absent {
            items[pin.group].push(pin.key.clone());
        }
    }
    for group in &mut items {
        group.sort();
        group.dedup();
    }
    items
}

impl Desktop {
    /// The collections an app can be put in; the file collection is the one after them.
    pub fn app_groups(&self) -> usize {
        self.names.len().saturating_sub(1).max(DESK_GROUPS.len())
    }
    /// The index of the file collection, the last one.
    pub fn files(&self) -> usize {
        self.app_groups()
    }
    /// The extra surface after the collections: the board on the right.
    pub fn board(&self) -> usize {
        self.names.len()
    }
    /// Read the collections from the configuration, without looking at the desktop yet.
    pub fn from_desk(desk: &Desk) -> Desktop {
        let mut d = Desktop::default();
        d.read(desk);
        d
    }
    fn read(&mut self, desk: &Desk) {
        self.names = desk.groups.iter().map(|g| g.name.clone()).chain(std::iter::once(desk.file.name.clone())).collect();
        self.pos = desk.groups.iter().map(|g| g.pos).chain(std::iter::once(desk.file.pos)).chain(std::iter::once(desk.board_pos)).collect();
        self.pins = desk.pins.clone();
        self.excluded = desk.hidden.clone();
        self.enabled = desk.enabled;
        self.board_enabled = desk.board;
        self.board_clock = desk.board_clock;
        self.life_collapsed = desk.life_collapsed;
        self.double_click_hide = desk.double_click_hide;
        if !self.double_click_hide {
            self.last = None;
            self.hidden = false;
        }
        if !desk.enabled || !desk.expand_on_hover {
            self.expanded = None;
        }
        if self.items.len() != self.names.len() {
            self.items = vec![Vec::new(); self.names.len()];
        }
    }
    /// Take the configuration as it is now and sort the desktop again.
    pub fn configure(&mut self, desk: &Desk) {
        let before = self.names.len();
        self.read(desk);
        if self.names.len() != before {
            self.expanded = None;
        }
        self.scan();
    }

    pub fn scan(&mut self) -> bool {
        let mut files = vec![];
        for folder in smooth_platform::apps::desktop_dirs() {
            let Ok(read) = folder.read_dir() else { continue };
            for file in read.flatten() {
                let path = file.path();
                if file.metadata().is_ok_and(|m| m.file_attributes() & 6 == 0) {
                    if let Some(s) = path.to_str() {
                        files.push(s.to_string());
                    }
                }
            }
        }
        let items = organize(files, &self.pins, &self.excluded, self.app_groups());
        if self.items == items {
            return false;
        }
        self.items = items;
        true
    }
    /// Whether a key is among what the collections show now.
    pub fn lists(&self, key: &str) -> bool {
        self.items.iter().flatten().any(|k| k.eq_ignore_ascii_case(key))
    }
    /// The group a key is in now: by hand, or where the desktop would put it.
    pub fn group_of(&self, key: &str) -> Option<usize> {
        if let Some(g) = pinned(&self.pins, key) {
            return (g < self.app_groups()).then_some(g);
        }
        if app_of(key).is_some() {
            return None;
        }
        auto_group(Path::new(key))
    }
    /// The desktop shortcut of an app, when there is one, so it is moved rather than shown twice.
    pub fn shortcut_of(&self, name: &str) -> Option<&str> {
        self.items
            .iter()
            .flatten()
            .filter(|k| app_of(k).is_none() && app_like(k))
            .find(|k| Path::new(k).file_stem().is_some_and(|s| s.to_string_lossy().eq_ignore_ascii_case(name)))
            .map(String::as_str)
    }

    pub(crate) fn click(&mut self, now: Instant, x: i32, y: i32) {
        let interval = Duration::from_millis(unsafe { GetDoubleClickTime() } as u64);
        let width = unsafe { GetSystemMetrics(SM_CXDOUBLECLK) }.max(2);
        let height = unsafe { GetSystemMetrics(SM_CYDOUBLECLK) }.max(2);
        if self.last.is_some_and(|(t, a, b)| now.duration_since(t) <= interval && (x - a).abs() <= width / 2 && (y - b).abs() <= height / 2) {
            self.hidden = !self.hidden;
            self.last = None;
        } else {
            self.last = Some((now, x, y));
        }
    }

    pub fn press(&mut self, now: Instant, x: i32, y: i32) -> bool {
        if !self.double_click_hide {
            return false;
        }
        let point = POINT { x, y };
        let window = unsafe { WindowFromPoint(point) };
        let target = class(window);
        let root = class(unsafe { GetAncestor(window, GA_ROOT) });
        let was_hidden = self.hidden;
        if matches!(root.as_str(), "WorkerW" | "Progman") && (matches!(target.as_str(), "WorkerW" | "Progman" | "SHELLDLL_DefView") || target == "SysListView32" && blank_list(point)) {
            self.click(now, x, y);
        } else {
            self.last = None;
        }
        if was_hidden == self.hidden {
            return false;
        }
        self.visibility(true, now);
        true
    }

    pub(crate) fn visibility(&mut self, desktop: bool, now: Instant) -> bool {
        let visible = desktop && !self.hidden && (self.enabled || self.board_enabled);
        let mut changed = self.visible != visible;
        if visible && self.enabled && (changed || self.checked.is_none_or(|t| t.elapsed().as_secs() >= 3)) {
            changed |= self.scan();
            self.checked = Some(now);
        }
        self.visible = visible;
        if !visible {
            self.expanded = None;
        }
        changed
    }
}

// MSAA child zero is the list itself. An icon has its own child id.
fn blank_list(pt: POINT) -> bool {
    use windows::Win32::System::Variant::{VARIANT, VT_I4};
    use windows::Win32::UI::Accessibility::AccessibleObjectFromPoint;
    let mut object = None;
    let mut child = VARIANT::default();
    unsafe {
        if AccessibleObjectFromPoint(pt, &mut object, &mut child).is_err() {
            return false;
        }
        let value = &child.Anonymous.Anonymous;
        value.vt == VT_I4 && value.Anonymous.lVal == 0
    }
}

fn label_width(sh: &Shared, name: &str) -> f32 {
    (sh.measure(name, 14., 600, None).0 + 8.).max(42.)
}
fn tile_start(sh: &Shared, name: &str) -> f32 {
    16. + label_width(sh, name) + 8.
}

pub fn bounds(d: &Desktop, sh: &Shared, ctx: Ctx, i: usize, open: bool) -> Rect {
    if i == d.board() {
        let w = 330.0_f32.min(ctx.w - 32.0);
        // Anchor the header to its expanded position, including near the bottom edge.
        let h = (if d.board_clock { 556.0_f32 } else { 462.0_f32 }).min(ctx.h - 120.0);
        let default = ((ctx.w - w - 26.0).clamp(0.0, (ctx.w - w).max(0.0)), ((ctx.h - h) / 2.0).clamp(24.0, (ctx.h - h - 24.0).max(24.0)));
        let (x, y) = d.pos.get(i).copied().flatten().map_or(default, |p| (p[0], p[1]));
        let x = x.clamp(0.0, (ctx.w - w).max(0.0));
        let y = y.clamp(0.0, (ctx.h - h).max(0.0));
        let compact = 82.0 + if d.board_clock { (h - 432.0).clamp(42.0, 112.0) } else { 0.0 };
        return rect(x, y, w, if d.life_collapsed { compact.min(h) } else { h });
    }
    let name = d.names.get(i).map(String::as_str).unwrap_or("");
    let count = d.items.get(i).map_or(0, Vec::len) as f32;
    if i == d.files() {
        let chip = sh.measure(&(count as usize).to_string(), 12., 600, None).0 + 16.;
        let need = 54. + sh.measure(name, 15., 600, None).0 + 12. + chip + 14.;
        let w = if open { (ctx.w * 0.27).clamp(300., 380.).min(ctx.w * 0.46).max(need) } else { 228.0_f32.max(need) };
        let w = w.min(ctx.w);
        let top = if d.alongside { 100. } else { 28. };
        let (x, y) = d.pos.get(i).copied().flatten().map_or((ctx.w - w - 26., top), |p| (p[0], p[1]));
        let h = if open { (FILE_HEADER + 12. + ROW * count.max(1.)).min((ctx.h - y - 88.).clamp(100., 392.)) } else { FILE_HEADER };
        let x = x.clamp(0., (ctx.w - w).max(0.));
        let y = y.clamp(0., (ctx.h - h).max(0.));
        return rect(x, y, w, h);
    }
    let app = d.app_groups() as f32;
    let start = tile_start(sh, name);
    let pitch = ((ctx.h - 108.) / app.max(1.)).clamp(37., 68.);
    let height = if open { (pitch - 6.).min(62.) } else { (pitch - 8.).min(42.) };
    let width = if open { (start + count.max(1.) * APP_STEP + 6.).max(220.) } else { (start + 4. * 32. + 10.).max(204.) };
    let width = width.min(ctx.w);
    let left = 26.;
    let top = (ctx.h - 86. - app * pitch).max(12.);
    let (x, y) = d.pos.get(i).copied().flatten().map_or((left, top + i as f32 * pitch), |p| (p[0], p[1]));
    let x = x.clamp(0., (ctx.w - width).max(0.));
    let y = y.clamp(0., (ctx.h - height).max(0.));
    rect(x, y, width, height)
}

pub fn draw(ui: &mut Ui, i: usize, open: bool) {
    if i == ui.st.desktop.board() {
        crate::views::board::draw(ui);
        return;
    }
    let area = ui.p.area();
    let c = ui.c;
    let files = ui.st.desktop.files();
    let hidden = !ui.st.desktop.excluded.is_empty();
    let expand = if ui.st.cfg.desk.expand_on_hover { Act::None } else { Act::DeskExpand(i) };
    let group_name = ui.st.desktop.names.get(i).cloned().unwrap_or_default();
    if i == files {
        {
            let spot = ui.spot(rect(0., 0., area.w, FILE_HEADER), &group_name, 12., expand);
            spot.drag = Some(DRAG.into());
            if hidden {
                spot.alt = Act::Open(What::Menu(Menu::DeskGroup(i)));
            }
        }
        let items = &ui.st.desktop.items[i];
        // A folder in a soft tile, the name, and the count in a chip on the right.
        let tile = rect(14., (FILE_HEADER - 30.) / 2., 30., 30.);
        ui.p.fill(tile, 10., c.track);
        ui.p.icon(g::FOLDER, tile, 18., c.text);
        let mut head = rect(14., 0., area.w - 28., FILE_HEADER);
        head.cut_left(40.);
        let shown = items.len().to_string();
        let nw = ui.p.measure(&shown, 12., 600) + 16.;
        let chip = rect(head.right() - nw, (FILE_HEADER - 24.) / 2., nw, 24.);
        ui.p.fill(chip, 12., c.track);
        ui.center(&shown, chip, 12., 600, c.dim);
        ui.text(&group_name, head, 15., 600, c.text);
        if open {
            ui.p.fill(rect(16., FILE_HEADER - 1., area.w - 32., 1.), 0.5, c.track);
            ui.out.body = Some((rect(8., FILE_HEADER, area.w - 16., area.h - FILE_HEADER - 10.), ROW * items.len() as f32));
            if items.is_empty() {
                ui.center(tr("No files on the desktop"), area.inset(0., 0.).offset(0., 18.), 13., 400, c.dim);
            }
        }
        return;
    }
    let lw = label_width(ui.p.shared(), &group_name);
    let start = tile_start(ui.p.shared(), &group_name);
    {
        let spot = ui.spot(rect(16., 0., lw, area.h), &group_name, 12., expand);
        spot.drag = Some(DRAG.into());
        // App groups offer adding apps; any group offers bringing hidden things back.
        if i < files || hidden {
            spot.alt = Act::Open(What::Menu(Menu::DeskGroup(i)));
        }
    }
    ui.text(&group_name, rect(16., 0., lw, area.h), 14., 600, c.text);
    ui.p.fill(rect(start - 8., area.cy() - 8., 1., 16.), 0.5, c.track);
    let items = &ui.st.desktop.items[i];
    let step = if open { APP_STEP } else { 32. };
    let limit = if open { ((area.w - start) / step) as usize } else { 4 };
    for (k, key) in items.iter().take(limit).enumerate() {
        let mut tile = rect(start + k as f32 * step, 3., step, area.h - 6.);
        let (name, act, menu, icon) = match app_of(key) {
            Some(id) => (ui.st.app_name(id), Act::Launch(id.to_string()), Menu::App(id.to_string()), IconRef::App(id.to_string())),
            None => (Path::new(key).file_stem().unwrap_or_default().to_string_lossy().into_owned(), Act::Url(key.clone()), Menu::File(key.clone()), IconRef::App(key.clone())),
        };
        let spot = ui.spot(tile, &name, 12., act);
        spot.alt = Act::Open(What::Menu(menu));
        if open {
            let label = tile.cut_bottom(23.);
            ui.center(&name, label.inset(3., 0.), 12., 400, c.text);
        }
        let side = if open { 28. } else { 22. };
        ui.picture(&icon, tile.center(side, side));
    }
    if i == 4 && open && items.len() < limit {
        let mut tile = rect(start + items.len() as f32 * step, 3., step, area.h - 6.);
        ui.spot(tile, tr("Recycle Bin"), 12., Act::Url("shell:RecycleBinFolder".into()));
        let label = tile.cut_bottom(23.);
        ui.center(tr("Recycle Bin"), label, 12., 400, c.text);
        ui.p.icon(g::DELETE, tile, 23., c.dim);
    }
}

pub fn body(ui: &mut Ui) {
    let mut area = ui.p.area();
    let files = ui.st.desktop.files();
    for path in &ui.st.desktop.items[files] {
        let mut row = area.cut_top(ROW).inset(3., 1.);
        // Keep every hit target even when only one scroll tile is being painted.
        let name = Path::new(path).file_name().unwrap_or_default().to_string_lossy();
        let spot = ui.spot(row, &name, 12., Act::Url(path.clone()));
        spot.alt = Act::Open(What::Menu(Menu::File(path.clone())));
        spot.tip = Some(name.to_string());
        row.cut_left(8.);
        ui.picture(&IconRef::File(path.clone()), row.cut_left(32.).center(28., 28.));
        row.cut_left(10.);
        row.cut_right(12.);
        if ui.p.sees(row) {
            ui.text(&name, row, 13.5, 500, ui.c.text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_move_and_add_apps() {
        let steam = r"C:\Users\me\Desktop\Steam.lnk";
        let game = r"C:\Users\me\Desktop\燕云十六声.lnk";
        let exe = r"C:\Program Files\Tool\tool.exe";
        let pins = vec![DeskPin { key: steam.into(), group: 0 }, DeskPin { key: key_of_app("steam:440"), group: 3 }, DeskPin { key: exe.into(), group: 0 }];
        let items = organize(vec![steam.into(), game.into(), r"C:\Users\me\Desktop\notes.txt".into()], &pins, &[], 5);
        assert_eq!(items[0], [exe, steam], "one moved by hand, one added from elsewhere");
        assert_eq!(items[3], [key_of_app("steam:440")], "an app that is not a file");
        assert_eq!(items[4], [game], "a game nobody named still goes to the catch-all group");
        assert_eq!(items[5], [r"C:\Users\me\Desktop\notes.txt"]);
        let hidden = vec![game.to_string(), key_of_app("steam:440")];
        let out = organize(vec![steam.into(), game.into(), r"C:\Users\me\Desktop\notes.txt".into()], &pins, &hidden, 5);
        assert!(out.iter().flatten().all(|k| k.as_str() != r"C:\Users\me\Desktop\燕云十六声.lnk" && k.as_str() != key_of_app("steam:440")));
    }

    #[test]
    fn knows_what_can_go_in_a_collection() {
        assert!(app_like(r"C:\a\Steam.LNK") && app_like("C:\\a\\game.url") && app_like("C:\\a\\tool.exe"));
        assert!(!app_like(r"C:\a\notes.txt"));
        assert_eq!(app_of(&key_of_app("steam:440")), Some("steam:440"));
        assert_eq!(app_of(r"C:\a\Steam.lnk"), None);
        assert_eq!(key_of(r"C:\a\tool.exe"), r"C:\a\tool.exe");
        assert_eq!(key_of("steam:440"), "app:steam:440");
        let mut d = Desktop { pins: vec![DeskPin { key: r"C:\a\Steam.lnk".into(), group: 0 }], excluded: vec![], ..Default::default() };
        assert_eq!(d.group_of(r"c:\A\steam.lnk"), Some(0), "paths do not care about case");
        assert_eq!(d.group_of(r"C:\a\Other.lnk"), Some(4));
        assert_eq!(d.group_of(r"C:\a\notes.txt"), None);
        d.items[0] = vec![r"C:\a\Steam.lnk".into()];
        assert_eq!(d.shortcut_of("STEAM"), Some(r"C:\a\Steam.lnk"));
    }
}
