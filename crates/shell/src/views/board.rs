use super::bar::greeting;
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::{long_date, tr};
use smooth_core::rect;
pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(22.0, 20.0);
    let day = st.today();

    // Page::hit searches in reverse. Register the drag surface first so
    // controls added later retain their normal clicks and hover effects.
    let area = ui.p.area();
    let background = ui.spot(area, tr("Move"), 0.0, Act::None);
    background.drag = Some(crate::desktop::DRAG.into());
    background.glow = None;

    let mut head = a.cut_top(42.0);
    let collapsed = st.cfg.desk.life_collapsed;
    let label = if collapsed { tr("Expand focus and chores") } else { tr("Collapse focus and chores") };
    let toggle = Act::Set(std::rc::Rc::new(|c| c.desk.life_collapsed ^= true));
    let button = head.cut_right(36.0).center(34.0, 34.0);
    ui.icon_button(button, if collapsed { g::DOWN } else { g::UP }, label, toggle).tip = Some(label.into());
    let welcome = head.cut_top(23.0);
    ui.text(&greeting(st), welcome, 15.0, 700, c.text);
    ui.text(&long_date(day), head, 12.0, 400, c.dim);
    ui.spot(head, tr("Add to today"), 10.0, Act::AgendaAdd).drag = Some(crate::desktop::DRAG.into());
    if st.cfg.desk.board_clock {
        let minutes = smooth_core::date::minutes(st.now);
        let clock = if st.h24() { format!("{:02}:{:02}", minutes / 60, minutes % 60) } else { st.clock(minutes) };
        let height = if collapsed { a.h } else { (a.h - 350.0).clamp(42.0, 112.0) };
        let time_area = a.cut_top(height);
        let size = (time_area.w * f32::from(st.cfg.desk.clock_width) / ui.p.measure(&clock, 100.0, 600).max(1.0)).min(height / 1.15);
        ui.center(&clock, time_area, size, 600, c.text);
    }
    if collapsed {
        return;
    }
    use crate::life::{snapshot, time};
    let v = snapshot();
    let now = smooth_platform::util::now() * 1000;
    a.cut_top(6.0);
    let mut tabs = a.cut_top(36.0);
    for (label, focus) in [("专注", true), ("琐事", false)] {
        ui.button(tabs.cut_left(139.0), None, label, if focus == v.mode { Kind::Primary } else { Kind::Normal }, Act::Life("mode", String::new(), focus as i64));
        tabs.cut_left(8.0);
    }
    a.cut_top(10.0);
    ui.text(&v.heading, a.cut_top(34.0), 21.0, 600, c.text);
    ui.text(&v.info, a.cut_top(24.0), 12.0, 400, c.dim);
    a.cut_top(10.0);
    let mut foot = a.cut_bottom(78.0);
    let mut label = foot.cut_top(32.0);
    if v.mode {
        ui.button(label.cut_left(138.0), None, "切换时段", Kind::Quiet, Act::Life("next", String::new(), 0));
    }
    if v.pages > 1 {
        ui.button(label.cut_right(132.0), None, &format!("下一页  {}/{}", v.page + 1, v.pages), Kind::Quiet, Act::Life("page", String::new(), 0));
    }
    foot.cut_top(6.0);
    let mut row = foot.cut_top(38.0);
    ui.button(row.cut_left(139.0), Some(g::ADD), "专注时段", Kind::Normal, Act::Life("edit", String::new(), 1));
    ui.button(row.cut_right(139.0), Some(g::ADD), "记琐事", Kind::Normal, Act::Life("edit", String::new(), 0));
    if v.rows.is_empty() {
        let panel = a.inset(0.0, 12.0);
        ui.p.fill(panel, 18.0, c.accent.alpha(0.08));
        let mut content = panel.inset(16.0, 20.0);
        ui.p.icon(g::CALENDAR, content.cut_top(32.0).cut_left(24.0), 18.0, c.accent);
        content.cut_top(8.0);
        ui.text(if v.mode { "从一段想保护的时间开始" } else { "暂时没有待处理的琐事" }, content.cut_top(30.0), 16.0, 600, c.text);
        ui.text(if v.mode { "点「专注时段」填写时间和待办" } else { "这段时间留给自己" }, content.cut_top(24.0), 12.0, 400, c.dim);
    }
    let h = (a.h / 3.0).min(64.0);
    for t in v.rows {
        let id = t["id"].as_str().unwrap_or("");
        let card = a.cut_top(h).inset(0.0, 3.0);
        ui.p.fill(card, 13.0, c.accent.alpha(0.09));
        let mut r = card.inset(9.0, 0.0);
        let name = t["title"].as_str().unwrap_or("");
        if t["kind"] == "item" {
            let done = t["checked"] == true;
            ui.text(if done { "✓" } else { "○" }, r.cut_left(25.0), 17.0, 600, c.accent);
            ui.text(name, r, 14.0, 500, if done { c.faint } else { c.text });
            ui.spot(card, name, 12.0, Act::Life("check", id.into(), t["index"].as_i64().unwrap_or(0)));
        } else if v.mode {
            ui.text("时段待办", r.cut_left(150.0), 14.0, 600, c.text);
            ui.button(r, None, "编辑时段", Kind::Quiet, Act::Life("edit", id.into(), 1));
        } else {
            let num = |k: &str| t[k].as_i64().unwrap_or(0);
            let slot = num("slot");
            let limit = num("limit");
            let due = num("due");
            ui.button(r.cut_right(51.0).center(51.0, 32.0), None, "完成", Kind::Normal, Act::Life("done", id.into(), 0));
            if due > 0 && due <= now {
                ui.button(r.cut_right(54.0).center(54.0, 32.0), None, "+15分", Kind::Quiet, Act::Life("later", id.into(), 15));
            }
            let sub = if limit == 0 {
                "待标注当天专注".into()
            } else if slot == 0 {
                format!("时间不足 · {} 前", time(limit))
            } else if slot > now + 1000 {
                format!("建议 {} · {}分", time(slot), num("minutes"))
            } else if limit < i64::MAX {
                format!("{} 前 · {}分", time(limit), num("minutes"))
            } else {
                format!("现在可做 · {}分", num("minutes"))
            };
            ui.text(name, rect(r.x, r.cy() - 21.0, r.w - 3.0, 22.0), 14.0, 600, c.text);
            ui.text(&sub, rect(r.x, r.cy() + 1.0, r.w - 3.0, 19.0), 11.5, 400, if slot == 0 { c.bad } else { c.accent });
            ui.spot(r, "编辑琐事", 10.0, Act::Life("edit", id.into(), 0));
        }
    }
}
