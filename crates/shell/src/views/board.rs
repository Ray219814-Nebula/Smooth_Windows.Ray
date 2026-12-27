//! The board on the right of the desktop: the hour, the weather, music and what comes next.
use super::bar::{degrees, greeting, music_color, percent, sky_glyph};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::date::{clock, minutes};
use smooth_core::i18n::{long_date, tr};
use smooth_core::rect;

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(20.0, 18.0);
    let day = st.today();

    let mut head = a.cut_top(22.0);
    ui.text(&greeting(st), head.cut_left((head.w - 150.0).max(0.0)), 12.5, 400, c.dim);
    ui.right(&long_date(day), head, 12.0, 400, c.faint);

    a.cut_top(2.0);
    let hour = a.cut_top(64.0);
    ui.text(&st.clock(minutes(st.now)), hour, 60.0, 600, c.text);
    ui.spot(hour, tr("Home"), 14.0, Act::Open(What::Home)).detail = tr("Home").into();

    let mut weather = a.cut_top(26.0);
    if let Some(w) = &st.weather {
        ui.p.text(sky_glyph(w.sky, w.day), weather.cut_left(24.0), Ui::style(18.0, 400, c.text, Align::Left));
        weather.cut_left(6.0);
        ui.text(&degrees(st, w.temp), weather.cut_left(54.0), 14.0, 600, c.text);
        if let Some(town) = &st.cfg.weather.town {
            ui.right(&town.name, weather, 12.0, 400, c.dim);
        }
        ui.spot(weather, tr("Weather"), 10.0, Act::Toggle(What::Weather));
    } else {
        ui.text("—", weather.cut_left(40.0), 14.0, 400, c.faint);
    }

    a.cut_top(8.0);
    let music = a.cut_top(76.0);
    let cover = rect(music.x, music.y, 52.0, 52.0);
    if let Some(t) = &st.track {
        match &st.cover {
            Some(k) => ui.p.image(&k.1, cover, 10.0, 1.0),
            None => {
                ui.p.fill(cover, 10.0, c.track);
                ui.p.icon(g::HEADPHONES, cover, 22.0, c.dim);
            }
        }
        let mut text = rect(cover.right() + 12.0, music.y, music.right() - cover.right() - 12.0, 52.0);
        ui.text(&t.title, text.cut_top(22.0), 14.0, 600, c.text);
        ui.text(if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist }, text.cut_top(18.0), 12.0, 400, c.dim);
        if t.duration > 0.0 {
            let v = (t.now() / t.duration).clamp(0.0, 1.0) as f32;
            let line = rect(music.x, music.y + 60.0, music.w, 4.0);
            ui.p.fill(line, 2.0, c.track);
            if v > 0.0 {
                ui.p.fill(rect(line.x, line.y, (line.w * v).max(3.0), 4.0), 2.0, music_color(st));
            }
        }
        ui.spot(music, tr("Home"), 12.0, Act::Open(What::Home));
    } else {
        ui.p.fill(cover, 10.0, c.track);
        ui.p.icon(g::HEADPHONES, cover, 22.0, c.dim);
        ui.text(tr("Nothing playing"), rect(cover.right() + 12.0, music.y + 16.0, music.right() - cover.right() - 12.0, 22.0), 13.0, 400, c.dim);
    }

    a.cut_top(8.0);
    let mut next = a.cut_top(24.0);
    ui.p.icon(g::CALENDAR, next.cut_left(16.0), 12.0, c.dim);
    next.cut_left(6.0);
    if let Some((start, end, title, _, _)) = st.agenda(day).into_iter().find(|e| e.1.max(e.0) > st.now) {
        let when = if end - start >= 86400 { tr("All day").to_string() } else { clock(minutes(start), st.h24()) };
        ui.text(&when, next.cut_left(60.0), 12.0, 600, c.dim);
        ui.text(&title, next, 12.5, 400, c.text);
        ui.spot(next, tr("Home"), 10.0, Act::Open(What::Home));
    } else {
        ui.text(tr("Nothing planned"), next, 12.5, 400, c.faint);
    }

    let mut foot = a.cut_bottom(18.0);
    ui.p.icon(g::CPU, foot.cut_left(14.0), 12.0, c.faint);
    foot.cut_left(3.0);
    ui.text(&percent(st.stats.cpu), foot.cut_left(38.0), 11.5, 500, c.faint);
    foot.cut_left(10.0);
    ui.p.icon(g::MEMORY, foot.cut_left(14.0), 12.0, c.faint);
    foot.cut_left(3.0);
    let memory = if st.stats.mem_total > 0 { st.stats.mem_used as f32 / st.stats.mem_total as f32 } else { 0.0 };
    ui.text(&percent(memory), foot.cut_left(38.0), 11.5, 500, c.faint);
}
