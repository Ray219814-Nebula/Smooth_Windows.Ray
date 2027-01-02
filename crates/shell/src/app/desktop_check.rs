use super::*;
use crate::surface::Place;

#[test]
#[ignore = "requires a Windows desktop and a disposable SMOOTH_HOME"]
fn desktop_roundtrip() -> Result<()> {
    let home = std::env::var_os("SMOOTH_HOME").expect("isolated test profile");
    assert!(std::path::Path::new(&home).join("desktop-test.flag").exists());
    unsafe { RoInitialize(RO_INIT_SINGLETHREADED)? };
    let _queue =
        unsafe { CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })? };
    unsafe { windows::Win32::System::Ole::OleInitialize(None)? };
    let mut a = App::new(Run { trial: true, hands_off: true, screens: 1 })?;
    a.st.desktop.alongside = true;
    a.tick(Tick::Desktop);
    a.settle();
    let h = a.screens[0].desktop_input().unwrap();
    assert_ne!(h, a.screens[0].input);
    let scale = a.screens[0].scale;
    // Hovering the desktop while the bar is tucked away must not schedule a bloom.
    let side = a.screens[0].side;
    a.screens[0].side = Side::Gone;
    a.cancel(Tick::Reveal);
    a.input(win::Ev::Move(h, 80, 420));
    assert!(!a.waiting(Tick::Reveal));
    a.screens[0].side = side;
    let counts: Vec<usize> = a.st.desktop.items.iter().map(Vec::len).collect();
    let files = a.st.desktop.files();
    println!("desktop inventory {counts:?}");
    // Putting a desktop app in another collection, from the menu, and taking it out again.
    let moved = a.st.desktop.items[4].iter().find(|p| p.ends_with(".lnk") || p.ends_with(".url")).cloned().expect("a shortcut in the catch-all group");
    let at = crate::acts::At { monitor: a.st.main, slot: Slot::Desk(4), from: smooth_core::rect(0., 0., 0., 0.), x: 0., y: 0. };
    a.act(Act::DeskPin { key: moved.clone(), group: 3 }, at);
    a.settle();
    assert!(a.st.desktop.items[3].contains(&moved) && !a.st.desktop.items[4].contains(&moved));
    assert_eq!(a.st.cfg.desk.pins.iter().filter(|p| p.key == moved).map(|p| p.group).collect::<Vec<_>>(), [3]);
    a.save();
    assert_eq!(smooth_core::config::Config::load(&file("config.toml")).desk.pins.iter().filter(|p| p.key == moved).map(|p| p.group).collect::<Vec<_>>(), [3], "written to disk");
    a.act(Act::DeskUnpin { key: moved.clone() }, at);
    a.settle();
    a.save();
    assert!(!a.st.desktop.items[3].contains(&moved) && a.st.desktop.items[4].contains(&moved), "back where its name puts it");
    assert!(a.st.cfg.desk.pins.is_empty());
    println!("pinned and unpinned {moved}");
    // Taking an automatically sorted shortcut out of the collections, and bringing it back.
    let gone = a.st.desktop.items[4].iter().find(|p| p.ends_with(".lnk")).cloned().expect("a shortcut in the catch-all group");
    a.act(Act::DeskHide { key: gone.clone() }, at);
    a.settle();
    assert!(a.st.desktop.items.iter().flatten().all(|k| k != &gone), "hidden from every collection");
    assert!(a.st.cfg.desk.hidden.iter().any(|k| k.eq_ignore_ascii_case(&gone)));
    a.save();
    assert!(smooth_core::config::Config::load(&file("config.toml")).desk.hidden.iter().any(|k| k.eq_ignore_ascii_case(&gone)), "hidden on disk");
    a.act(Act::DeskUnhide, at);
    a.settle();
    assert!(a.st.desktop.items[4].contains(&gone), "back after being shown again");
    assert!(a.st.cfg.desk.hidden.is_empty());
    println!("hid and restored {gone}");
    // An app from the Start menu, which is not a file on the desktop.
    let app = crate::desktop::key_of_app("example.app!App");
    a.act(Act::DeskPin { key: app.clone(), group: 1 }, at);
    a.settle();
    assert!(a.st.desktop.items[1].contains(&app), "the app from Start is in its collection");
    assert!(a.st.cfg.desk.pins.iter().any(|p| p.key == app && p.group == 1));
    a.save();
    assert!(smooth_core::config::Config::load(&file("config.toml")).desk.pins.iter().any(|p| p.key == app), "saved on disk");
    a.act(Act::DeskUnpin { key: app.clone() }, at);
    a.settle();
    assert!(a.st.desktop.items.iter().flatten().all(|k| k != &app));
    assert!(a.st.cfg.desk.pins.is_empty());
    println!("added and removed an app from Start");
    // A collection the user makes, names, fills, drags and deletes.
    a.act(Act::DeskGroupAdd, at);
    a.settle();
    assert_eq!(a.st.cfg.desk.groups.len(), 6);
    assert_eq!(a.st.cfg.desk.groups[5].name, "新收纳夹");
    assert_eq!(a.st.field, Some(Field::DeskGroup(5)), "the new name is ready to type");
    a.st.drafts.insert(Field::DeskGroup(5), smooth_core::edit::TextBox::new("工作"));
    a.submit(Field::DeskGroup(5));
    a.settle();
    assert_eq!(a.st.cfg.desk.groups[5].name, "工作");
    assert_eq!(a.st.desktop.names[5], "工作");
    let work = crate::desktop::key_of_app("example.work!App");
    a.act(Act::DeskPin { key: work.clone(), group: 5 }, at);
    a.settle();
    assert!(a.st.desktop.items[5].contains(&work), "a custom collection holds what is put in it");
    a.act(Act::DeskPin { key: app.clone(), group: 5 }, at);
    a.settle();
    // Dragging its title moves it, and the place is kept.
    let r = a.screens[0].surface(Slot::Desk(5)).unwrap().rect;
    let (px, py) = (((r.x + 22.) * scale) as i32, ((r.y + 20.) * scale) as i32);
    a.input(win::Ev::Move(h, px, py));
    a.settle();
    a.input(win::Ev::Press(h, crate::win::Button::Left, px, py));
    a.input(win::Ev::Move(h, px + 160, py + 90));
    a.settle();
    a.input(win::Ev::Release(h, crate::win::Button::Left, px + 160, py + 90));
    a.settle();
    let placed = a.st.desktop.pos[5];
    assert!(placed.is_some(), "the collection follows the pointer");
    a.save();
    assert_eq!(smooth_core::config::Config::load(&file("config.toml")).desk.groups[5].pos, placed, "the place is written to disk");
    a.act(Act::DeskResetPositions, at);
    a.settle();
    assert!(a.st.cfg.desk.groups.iter().all(|g| g.pos.is_none()));
    a.act(Act::DeskGroupRemove(5), at);
    a.settle();
    assert_eq!(a.st.cfg.desk.groups.len(), 5);
    assert_eq!(a.st.desktop.names.len(), 6);
    assert!(a.st.cfg.desk.pins.iter().all(|p| p.group < 5), "pins to a deleted collection fall back");
    assert!(a.st.desktop.items.iter().flatten().all(|k| k != &app && k != &work), "its apps go back to where their names put them");
    a.save();
    assert_eq!(smooth_core::config::Config::load(&file("config.toml")).desk.groups.len(), 5, "the deletion is written");
    println!("made, named, dragged, reset and removed a collection");
    let n = a.st.desktop.names.len();
    for i in 0..n {
        let slot = Slot::Desk(i);
        let r = a.screens[0].surface(slot).unwrap().rect;
        a.input(win::Ev::Move(h, ((r.x + 22.) * scale) as i32, (r.cy() * scale) as i32));
        a.settle();
        let expanded = a.screens[0].surface(slot).unwrap();
        assert_eq!(expanded.what, What::Desk(i, true));
        assert!(expanded.rect.w > r.w);
        for j in 0..n {
            if i == j {
                continue;
            }
            let q = a.screens[0].surface(Slot::Desk(j)).unwrap().rect;
            let p = expanded.rect;
            assert!(p.right() <= q.x || q.right() <= p.x || p.bottom() <= q.y || q.bottom() <= p.y);
        }
        if i == files {
            let p = expanded.rect;
            let x = p.x + 52.;
            let y = p.y + 76.;
            let check = |a: &App| {
                let (s, Some(Place::Body(index))) = a.screens[0].hit(&a.st, x, y).unwrap() else { panic!("row hit") };
                let spot = a.screens[0].spot(s, Place::Body(index)).unwrap().0;
                let Act::Url(path) = &spot.act else { panic!("file action") };
                assert_eq!(path, &a.st.desktop.items[files][index]);
                assert!(std::path::Path::new(path).exists());
                index
            };
            assert_eq!(check(&a), 0);
            a.input(win::Ev::Wheel(h, -480, (x * scale) as i32, (y * scale) as i32));
            let index = check(&a);
            assert!(index > 0);
            println!("wheel hit row {index}");
            let mut opened = 0;
            for (j, path) in a.st.desktop.items[files].iter().enumerate() {
                let spot = expanded_spot(&a, j);
                assert!(matches!(&spot.act, Act::Url(p) if p == path));
                if std::path::Path::new(path).is_file() {
                    std::fs::File::open(path).expect("open read only");
                    opened += 1;
                } else {
                    std::fs::read_dir(path).expect("directory access");
                }
            }
            println!("opened {opened} files read-only, checked other directories");
        }
        a.input(win::Ev::Move(h, 0, 0));
        a.settle();
        assert_eq!(a.screens[0].surface(slot).unwrap().rect, r);
    }
    for (k, hidden) in [true, false].into_iter().enumerate() {
        let t = Instant::now() + Duration::from_secs(k as u64);
        a.st.desktop.click(t, 500, 500);
        a.st.desktop.click(t + Duration::from_millis(100), 500, 500);
        a.tick(Tick::Desktop);
        a.settle();
        assert_eq!(a.screens[0].surface(Slot::Desk(0)).is_none(), hidden);
        assert_eq!(a.screens[0].side == Side::Gone, hidden);
    }
    a.leave();
    Ok(())
}

fn expanded_spot(app: &App, index: usize) -> &crate::ui::Spot {
    let files = app.st.desktop.files();
    app.screens[0].spot(Slot::Desk(files), Place::Body(index)).unwrap().0
}
#[test]
#[ignore = "requires a Windows desktop and a disposable SMOOTH_HOME"]
fn settings_roundtrip() -> Result<()> {
    assert!(std::env::var_os("SMOOTH_HOME").is_some() && file("settings-test.flag").exists());
    unsafe { RoInitialize(RO_INIT_SINGLETHREADED)? };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA
        })?
    };
    unsafe { windows::Win32::System::Ole::OleInitialize(None)? };
    let mut a = App::new(Run { trial: true, hands_off: true, screens: 1 })?;
    a.tick(Tick::Desktop);
    a.settle();
    let board = a.st.desktop.board();
    let find = |a: &App, test: fn(&Act) -> bool| {
        let (i, slot) = a.front().unwrap();
        let page = &a.screens[i].surface(slot).unwrap().page;
        page.order().iter().filter_map(|&pos| page.spot(pos)).any(|spot| test(&spot.act))
    };
    a.open(What::Settings(Page::Look), None, None);
    a.settle();
    assert!(find(&a, |act| matches!(act, Act::ChooseWallpaper)));
    a.open(What::Widget(Island::Wallpaper), None, None);
    a.settle();
    assert!(find(&a, |act| matches!(act, Act::ChooseWallpaper)));
    a.close(false);
    a.st.net.bluetooth = Some(true);
    a.st.net.devices = vec![
        net::Bluetooth { id: "one".into(), name: "Headset".into(), audio: true, connected: true, output: Some("speaker".into()), ..Default::default() },
        net::Bluetooth { id: "two".into(), name: "Headset".into(), audio: true, ..Default::default() },
        net::Bluetooth { id: "three".into(), name: "Keyboard".into(), ..Default::default() },
    ];
    a.open(What::Quick(Quick::Bluetooth), None, None);
    a.settle();
    assert!(find(&a, |act| matches!(act, Act::BluetoothLink(id, false) if id == "one")));
    assert!(find(&a, |act| matches!(act, Act::BluetoothLink(id, true) if id == "two")));
    assert!(!find(&a, |act| matches!(act, Act::BluetoothLink(id, _) if id == "three")));
    assert!(find(&a, |act| matches!(act, Act::Output(id) if id == "speaker")));
    a.st.net.bt_pending = Some(("two".into(), true));
    a.dirty |= topic::NET;
    a.settle();
    assert!(!find(&a, |act| matches!(act, Act::BluetoothLink(..))));
    a.close(false);
    for (collections, life) in [(false, true), (true, true), (true, false), (false, false), (false, true)] {
        a.set(|c| {
            c.desk.enabled = collections;
            c.desk.board = life;
        });
        a.settle();
        assert_eq!(a.screens[0].surface(Slot::Desk(0)).is_some(), collections);
        assert_eq!(a.screens[0].surface(Slot::Desk(board)).is_some(), life);
    }
    a.set(|c| c.desk.life_collapsed = false);
    a.settle();
    let expanded = a.screens[0].surface(Slot::Desk(board)).unwrap().rect;
    let full = expanded.h;
    for collapsed in [true, false] {
        let surface = a.screens[0].surface(Slot::Desk(board)).unwrap();
        let arrow = surface.page.out.spots.iter().find(|s| matches!(s.act, Act::Set(_))).unwrap();
        a.act(arrow.act.clone(), a.keyboard());
        a.settle();
        let surface = a.screens[0].surface(Slot::Desk(board)).unwrap();
        assert_eq!(surface.rect.y, expanded.y);
        assert_eq!(surface.rect.h < full, collapsed);
        assert_eq!(surface.page.out.spots.iter().any(|s| matches!(s.act, Act::Life(..))), !collapsed);
        a.save();
        assert_eq!(Config::load(&file("config.toml")).desk.life_collapsed, collapsed);
    }
    a.st.desktop.hidden = true;
    a.set(|c| {
        c.desk.board_clock = false;
        c.desk.double_click_hide = false;
        c.desk.expand_on_hover = false;
        c.desk.life_reminders = false;
        c.desk.snow = false;
        c.bar.app_limit = 6;
    });
    a.settle();
    assert!(!a.st.desktop.hidden);
    assert!(a.screens[0].surface(Slot::Desk(board)).unwrap().rect.h < full);
    a.set(|c| c.desk.enabled = true);
    a.settle();
    let files = a.st.desktop.files();
    let header = a.screens[0].surface(Slot::Desk(files)).unwrap().page.out.spots[0].act.clone();
    assert!(matches!(header, Act::DeskExpand(i) if i == files));
    a.act(header, a.keyboard());
    a.settle();
    assert_eq!(a.st.desktop.expanded, Some(files));
    a.save();
    assert_eq!(Config::load(&file("config.toml")), a.st.cfg);
    a.message(Msg::WallpaperSet(Err("invalid image".into())));
    assert!(a.st.wallpaper_status.contains("invalid image") && !a.st.wallpaper_busy);
    a.message(Msg::WallpaperSet(Ok(None)));
    assert!(!a.st.wallpaper_busy);
    a.leave();
    Ok(())
}
