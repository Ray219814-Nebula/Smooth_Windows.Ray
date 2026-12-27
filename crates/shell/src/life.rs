//! Local task store. Each writer atomically replaces only its own copy.
//! A completion wins over a delayed edit, even after offline use.
use serde_json::{Value, json};
use smooth_platform::util;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

fn dir() -> std::path::PathBuf {
    util::data_dir().join("life").join("tasks")
}
fn millis() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}
fn rank(t: &Value) -> (bool, i64, &str) {
    (t["done"] == true, t["rev"].as_i64().unwrap_or(0), t["by"].as_str().unwrap_or(""))
}
fn read() -> Vec<Value> {
    let mut all = BTreeMap::<String, Value>::new();
    let Ok(files) = std::fs::read_dir(dir()) else { return vec![] };
    for entry in files.flatten() {
        let p = entry.path();
        if !p.extension().is_some_and(|e| e == "json") {
            continue;
        }
        let Some(t) = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { continue };
        let Some(id) = t["id"].as_str() else { continue };
        if id.is_empty() || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-') {
            continue;
        }
        if all.get(id).is_none_or(|v| rank(&t) > rank(v)) {
            all.insert(id.to_owned(), t);
        }
    }
    let mut list: Vec<_> = all.into_values().filter(|t| t["done"] != true).collect();
    list.sort_by_key(|t| (t["due"] == 0, t["due"].as_i64(), t["id"].as_str().unwrap_or("").to_string()));
    list
}
#[derive(Default)]
struct Board {
    tasks: Vec<Value>,
    page: usize,
    stamp: Option<SystemTime>,
    last_read: Option<std::time::Instant>,
    focus_mode: bool,
    offset: usize,
    error: bool,
    announced: std::collections::HashSet<(String, i64)>,
}
fn board() -> std::sync::MutexGuard<'static, Board> {
    static BOARD: OnceLock<Mutex<Board>> = OnceLock::new();
    BOARD
        .get_or_init(|| Mutex::new(Board { focus_mode: std::fs::read(util::data_dir().join("life/mode")).unwrap_or_default() != b"0", ..Default::default() }))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
pub fn refresh() -> bool {
    let stamp = std::fs::metadata(dir()).and_then(|m| m.modified()).ok();
    let mut b = board();
    if b.stamp == stamp && b.last_read.is_some_and(|s| s.elapsed().as_secs() < 10) {
        return false;
    }
    b.stamp = stamp;
    b.last_read = Some(std::time::Instant::now());
    let list = read();
    if b.tasks == list {
        return false;
    }
    b.tasks = list;
    b.page = 0;
    true
}

const MIN: i64 = 60000;
fn num(t: &Value, k: &str) -> i64 {
    t[k].as_i64().unwrap_or(0)
}
fn focus(t: &Value) -> bool {
    t["kind"] == "focus"
}
fn duration(t: &Value) -> i64 {
    num(t, "minutes").clamp(1, 1440) * MIN
}
fn day(ms: i64) -> String {
    let d = smooth_core::date::Date::from_days(util::to_local(ms / 1000).div_euclid(86400));
    format!("{:04}-{:02}-{:02}", d.y, d.m, d.d)
}
pub fn time(ms: i64) -> String {
    let local = util::to_local(ms / 1000);
    let hm = format!("{:02}:{:02}", local.rem_euclid(86400) / 3600, local.rem_euclid(3600) / 60);
    if day(ms) == day(millis()) { hm } else { format!("{} {}", &day(ms)[5..], hm) }
}
fn blocks(all: &[Value]) -> Vec<Value> {
    let mut v: Vec<_> = all.iter().filter(|t| focus(t)).cloned().collect();
    v.sort_by_key(|t| num(t, "start"));
    v
}
fn deadline(t: &Value, fs: &[Value]) -> i64 {
    let date = t["before"].as_str().unwrap_or("");
    if date.is_empty() {
        return i64::MAX;
    }
    fs.iter().map(|f| num(f, "start")).find(|s| day(*s) == date).unwrap_or(0)
}
fn plan(all: &[Value], now: i64) -> Vec<Value> {
    let fs = blocks(all);
    let mut jobs: Vec<_> = all.iter().filter(|t| !focus(t)).cloned().collect();
    for t in &mut jobs {
        if num(t, "minutes") == 0 {
            t["minutes"] = json!(match t["title"].as_str() {
                Some("理发") => 60,
                Some("取快递") => 15,
                _ => 10,
            });
        }
        t["limit"] = json!(deadline(t, &fs));
    }
    jobs.sort_by_key(|t| (num(t, "limit"), num(t, "due") == 0, num(t, "due"), duration(t)));
    let mut busy: Vec<_> = fs.iter().map(|f| (num(f, "start"), num(f, "end"))).collect();
    for t in &mut jobs {
        let len = duration(t);
        let limit = num(t, "limit");
        let mut at = now.max(num(t, "due"));
        for &(s, e) in &busy {
            if at + len <= s {
                break;
            }
            if at < e {
                at = e
            }
        }
        if limit == 0 || at + len > limit {
            t["slot"] = json!(0);
            continue;
        }
        t["slot"] = json!(at);
        busy.push((at, at + len));
        busy.sort_unstable();
    }
    jobs.sort_by_key(|t| (num(t, "slot"), num(t, "limit")));
    jobs
}
pub struct View {
    pub mode: bool,
    pub rows: Vec<Value>,
    pub page: usize,
    pub pages: usize,
    pub heading: String,
    pub info: String,
}
pub fn snapshot() -> View {
    let b = board();
    let now = millis();
    let fs = blocks(&b.tasks);
    let next = fs.iter().find(|f| num(f, "end") > now);
    let inside = next.is_some_and(|f| num(f, "start") <= now);
    let heading: String;
    let mut info: String;
    let mut rows = vec![];
    if b.focus_mode {
        let first = fs.iter().position(|f| num(f, "end") > now).unwrap_or(fs.len().saturating_sub(1));
        let idx = (first + b.offset) % fs.len().max(1);
        if let Some(f) = fs.get(idx) {
            heading = f["title"].as_str().unwrap_or("").into();
            info = format!("{} – {}   ·   {}/{}", time(num(f, "start")), time(num(f, "end")).split_whitespace().last().unwrap_or(""), idx + 1, fs.len());
            rows.push(f.clone());
            for (i, item) in f["items"].as_array().into_iter().flatten().enumerate() {
                rows.push(json!({"kind":"item","id":f["id"],"title":item["text"],"checked":item["checked"],"index":i}));
            }
        } else {
            heading = "标出你的专注时间".into();
            info = "每个时段有自己的待办，可随时调整".into();
        }
    } else {
        rows = plan(&b.tasks, now);
        if let Some(f) = next {
            if inside {
                heading = "专注时段内".into();
                info = format!("{} 结束 · 琐事安排在之后", time(num(f, "end")));
            } else {
                heading = format!("可用 {} 分钟", (num(f, "start") - now) / MIN);
                info = format!("下一段专注  {} · 可留空休息", time(num(f, "start")));
            }
        } else {
            heading = "自由安排".into();
            info = "没有后续专注时段 · 也可以休息".into();
        }
    }
    if b.error {
        info = "操作失败，请检查本地编辑器或存储".into();
    }
    let pages = rows.len().div_ceil(3).max(1);
    let page = b.page % pages;
    View { mode: b.focus_mode, rows: rows.into_iter().skip(page * 3).take(3).collect(), page, pages, heading, info }
}
pub fn act(op: &str, id: &str, n: i64) {
    match op {
        "page" => {
            board().page += 1;
            return;
        }
        "next" => {
            let mut b = board();
            b.offset += 1;
            b.page = 0;
            return;
        }
        "mode" => {
            let mut b = board();
            b.focus_mode = n == 1;
            b.page = 0;
            let _ = smooth_core::store::write_atomic(&util::data_dir().join("life/mode"), if b.focus_mode { b"1" } else { b"0" });
            return;
        }
        "edit" => {
            let editor = std::env::current_exe().unwrap_or_default().with_file_name("life-editor.py");
            let python = std::env::var_os("LIFE_PYTHON").unwrap_or_else(|| "pythonw.exe".into());
            board().error = !editor.is_file() || std::process::Command::new(python).arg(editor).arg(dir()).arg(if n == 1 { "focus" } else { "chore" }).arg(id).spawn().is_err();
            return;
        }
        _ => {}
    }
    let now = millis();
    let mut t = if op == "add" {
        json!({"id":format!("pc-{now}"),"title":id,"done":false,"due":if n==0 {0} else {now+n*60000},"rev":0})
    } else {
        let Some(mut old) = read().into_iter().find(|v| v["id"] == id) else { return };
        match op {
            "check" => {
                if let Some(v) = old["items"].get_mut(n as usize) {
                    v["checked"] = json!(v["checked"] != true)
                } else {
                    return;
                }
            }
            "done" => old["done"] = true.into(),
            "later" => old["due"] = (now + n * 60000).into(),
            _ => return,
        }
        old
    };
    t["by"] = "pc".into();
    t["rev"] = now.max(t["rev"].as_i64().unwrap_or(0) + 1).into();
    let path = dir().join(format!("{}.pc.json", t["id"].as_str().unwrap()));
    let failed = std::fs::create_dir_all(dir()).is_err() || smooth_core::store::write_atomic(&path, t.to_string().as_bytes()).is_err();
    board().error = failed;
    board().last_read = None;
    refresh();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn completed_beats_delayed_snooze() {
        assert!(rank(&json!({"done":true,"rev":10})) > rank(&json!({"done":false,"rev":99})));
    }
}

pub fn due_notice() -> Option<String> {
    let now = millis();
    let mut b = board();
    let fs = blocks(&b.tasks);
    for t in &b.tasks {
        if focus(t) {
            continue;
        }
        let d = deadline(t, &fs);
        let last = if d > 0 && d < i64::MAX { d - duration(t) } else { 0 };
        let id = t["id"].as_str()?.to_owned();
        for alarm in [num(t, "due"), last] {
            if alarm > 0 && alarm <= now && !b.announced.contains(&(id.clone(), alarm)) {
                let title = t["title"].as_str()?.to_owned();
                b.announced.insert((id, alarm));
                b.page = 0;
                return Some(title);
            }
        }
    }
    None
}

#[cfg(test)]
mod planning {
    use super::*;
    #[test]
    fn gaps_and_deadlines() {
        let n = 1700000000000i64;
        let mut a = vec![json!({"kind":"focus","start":n+30*MIN,"end":n+90*MIN}), json!({"title":"理发","minutes":60}), json!({"title":"晾衣服","before":day(n+30*MIN),"minutes":10})];
        let v = plan(&a, n);
        assert_eq!(v[0]["slot"], n);
        assert_eq!(v[1]["slot"], n + 90 * MIN);
        a[0]["start"] = json!(n + 5 * MIN);
        let v = plan(&a, n);
        assert_eq!(v[0]["slot"], 0);
        assert_eq!(v[0]["limit"], n + 5 * MIN);
        a.remove(0);
        assert_eq!(plan(&a, n)[0]["limit"], 0);
    }
}
