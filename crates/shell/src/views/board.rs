//! The board on the right of the desktop: the hour, the weather, music and what comes next.
use super::bar::{degrees, greeting, music_color, percent, sky_glyph};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::date::{clock, minutes};
use smooth_core::i18n::{long_date, tr};
use smooth_core::rect;
use smooth_platform::media::Cmd;

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(22.0, 20.0);
    let day = st.today();

    // The head is also the handle for moving the board.
    let head = a.cut_top(26.0);
    let grip = rect(head.x, head.cy() - 6.0, 10.0, 12.0);
    for i in 0..6 {
        ui.p.circle(grip.x + 2.0 + (i % 2) as f32 * 5.0, grip.y + 1.0 + (i / 2) as f32 * 4.5, 1.1, c.faint);
    }
    let mut header = rect(head.x + 16.0, head.y, head.w - 16.0, head.h);
    ui.text(&greeting(st), header.cut_left((header.w - 130.0).max(0.0)), 13.0, 500, c.dim);
    ui.right(&long_date(day), header, 12.0, 400, c.faint);
    let spot = ui.spot(head, tr("Move"), 10.0, Act::None);
    spot.drag = Some(crate::desktop::DRAG.into());

    a.cut_top(8.0);
    let hour = a.cut_top(92.0);
    ui.text(&st.clock(minutes(st.now)), hour, 76.0, 600, c.text);
    ui.spot(hour, tr("Home"), 14.0, Act::Open(What::Home)).detail = tr("Home").into();

    let mut weather = a.cut_top(30.0);
    if let Some(w) = &st.weather {
        ui.p.text(sky_glyph(w.sky, w.day), weather.cut_left(28.0), Ui::style(21.0, 400, c.text, Align::Left));
        weather.cut_left(4.0);
        ui.text(&degrees(st, w.temp), weather.cut_left(60.0), 16.0, 600, c.text);
        if let Some(town) = &st.cfg.weather.town {
            ui.right(&town.name, weather, 12.5, 400, c.dim);
        }
        ui.spot(weather, tr("Weather"), 10.0, Act::Toggle(What::Weather));
    } else {
        ui.text("—", rect(weather.x, weather.y + 4.0, 40.0, 22.0), 14.0, 400, c.faint);
    }

    a.cut_top(14.0);
    let line = a.cut_top(1.0);
    ui.p.fill(line, 0.5, c.faint.alpha(0.35));
    a.cut_top(14.0);

    let music = a.cut_top(124.0);
    let cover = rect(music.x, music.y, 92.0, 92.0);
    if let Some(t) = &st.track {
        match &st.cover {
            Some(k) => ui.p.image(&k.1, cover, 14.0, 1.0),
            None => {
                ui.p.fill(cover, 14.0, c.track);
                ui.p.icon(g::HEADPHONES, cover, 30.0, c.dim);
            }
        }
        let mut text = rect(cover.right() + 16.0, music.y + 4.0, (music.right() - cover.right() - 16.0).max(0.0), 84.0);
        ui.text(&t.title, text.cut_top(28.0), 15.5, 600, c.text);
        ui.text(if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist }, text.cut_top(20.0), 12.5, 400, c.dim);
        ui.spot(music, tr("Home"), 12.0, Act::Open(What::Home));
        let keys = rect(cover.right() + 16.0, music.y + 52.0, (music.right() - cover.right() - 16.0).max(0.0), 32.0);
        super::home::transport_keys(ui, keys, t.playing, t.can_prev.then_some(Cmd::Prev), Some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
        if t.duration > 0.0 {
            let v = (t.now() / t.duration).clamp(0.0, 1.0) as f32;
            let bar = rect(music.x, music.y + 108.0, music.w, 4.0);
            ui.p.fill(bar, 2.0, c.track);
            if v > 0.0 {
                ui.p.fill(rect(bar.x, bar.y, (bar.w * v).max(3.0), 4.0), 2.0, music_color(st));
            }
        }
        ui.spot(cover, if t.playing { tr("Pause") } else { tr("Play") }, 10.0, Act::Media(Cmd::Toggle));
        if t.duration > 0.0 && t.can_seek {
            let line = rect(music.x, music.y + 98.0, music.w, 20.0);
            let s = ui.spot(line, tr("Position"), 0.0, Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.glow = None;
            s.value = (t.now() / t.duration).clamp(0.0, 1.0) as f32;
        }
    } else {
        ui.p.fill(cover, 14.0, c.track);
        ui.p.icon(g::HEADPHONES, cover, 30.0, c.dim);
        ui.text(tr("Nothing playing"), rect(cover.right() + 16.0, music.y + 32.0, (music.right() - cover.right() - 16.0).max(0.0), 24.0), 13.5, 400, c.dim);
    }

    a.cut_top(14.0);
    let line = a.cut_top(1.0);
    ui.p.fill(line, 0.5, c.faint.alpha(0.35));
    a.cut_top(12.0);

    let mut today = a.cut_top(20.0);
    ui.text(tr("Today"), today.cut_left((today.w - 26.0).max(0.0)), 12.0, 600, c.dim);
    ui.icon_button(today.cut_right(22.0), g::ADD, tr("Add to today"), Act::AgendaAdd);
    let mut next = a.cut_top(30.0);
    if let Some((start, end, title, _, _)) = st.agenda(day).into_iter().find(|e| e.1.max(e.0) > st.now) {
        ui.p.icon(g::CALENDAR, next.cut_left(16.0), 12.0, c.dim);
        next.cut_left(6.0);
        let when = if end - start >= 86400 { tr("All day").to_string() } else { clock(minutes(start), st.h24()) };
        ui.text(&when, next.cut_left(64.0), 12.0, 600, c.dim);
        ui.text(&title, next, 13.0, 400, c.text);
        ui.spot(next, tr("Home"), 10.0, Act::Open(What::Home));
    } else {
        let row = next;
        ui.p.fill(row, 15.0, c.well);
        let mut bar = row.inset(14.0, 0.0);
        ui.p.icon(g::ADD, bar.cut_left(18.0), 15.0, c.dim);
        bar.cut_left(8.0);
        ui.text(tr("Add to today: lunch 13:00"), bar, 12.5, 400, c.faint);
        ui.spot(row, tr("Add to today"), 14.0, Act::AgendaAdd);
    }

    let mut foot = a.cut_bottom(22.0);
    ui.p.icon(g::CPU, foot.cut_left(14.0), 12.0, c.faint);
    foot.cut_left(3.0);
    ui.text(&percent(st.stats.cpu), foot.cut_left(38.0), 11.5, 500, c.faint);
    foot.cut_left(10.0);
    ui.p.icon(g::MEMORY, foot.cut_left(14.0), 12.0, c.faint);
    foot.cut_left(3.0);
    let memory = if st.stats.mem_total > 0 { st.stats.mem_used as f32 / st.stats.mem_total as f32 } else { 0.0 };
    ui.text(&percent(memory), foot.cut_left(38.0), 11.5, 500, c.faint);
}
