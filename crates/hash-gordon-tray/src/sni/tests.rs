use std::sync::mpsc::sync_channel;

use hash_gordon::{Event, Overview, Status};
use ksni::{MenuItem, Tray as _};

use super::{Icon, picture};

#[test]
fn every_menu_entry_sends_its_event() {
    let (events, heard) = sync_channel(crate::EVENTS);
    let mut icon = Icon { events, paused: true, autostart: false, seen: Overview::of("", 0) };
    for entry in icon.menu() {
        match entry {
            MenuItem::Standard(item) if item.enabled => (item.activate)(&mut icon, None),
            MenuItem::Checkmark(item) => (item.activate)(&mut icon, None),
            _ => {}
        }
    }
    icon.activate(0, 0, None);
    let labels: Vec<String> = icon
        .menu()
        .into_iter()
        .filter_map(|entry| match entry {
            MenuItem::Standard(item) if item.enabled => Some(item.label),
            _ => None,
        })
        .collect();
    assert_eq!(labels, ["Settings...", "Open log", "Scan all downloads", "Quit"]);
    let said: Vec<Event> = heard.try_iter().collect();
    let entries = [Event::Settings, Event::Log, Event::Scan, Event::Pause, Event::Autostart];
    assert_eq!(said, [&entries[..], &[Event::Quit, Event::Settings]].concat());
}

#[test]
fn the_menu_shows_the_state_it_holds() {
    let (events, _heard) = sync_channel(crate::EVENTS);
    let icon = Icon { events, paused: true, autostart: false, seen: Overview::of("", 0) };
    let checks: Vec<(String, bool)> = icon
        .menu()
        .into_iter()
        .filter_map(|entry| match entry {
            MenuItem::Checkmark(item) => Some((item.label, item.checked)),
            _ => None,
        })
        .collect();
    let expected = [("Pause".to_owned(), true), ("Start at login".to_owned(), false)];
    assert_eq!(checks, expected);
    assert_eq!(
        (icon.id().as_str(), icon.title().as_str()),
        ("hash-gordon", "Hash Gordon (paused)")
    );
    assert_eq!(
        icon.icon_pixmap().first().map(|shown| shown.data.clone()),
        Some(picture(Status::Paused).data)
    );
}

#[test]
fn the_tooltip_and_the_top_of_the_menu_say_why() {
    let (events, _heard) = sync_channel(crate::EVENTS);
    let seen = Overview::of("9\tUNVERIFIED\t-\t1\t2\ta_b\n", 10);
    let icon = Icon { events, paused: false, autostart: false, seen };
    let said = "Unverified: a_b: nothing confirms it";
    assert_eq!(icon.tool_tip().title, "Hash Gordon");
    assert_eq!(icon.tool_tip().description, [said, "UNVERIFIED  a_b"].join("\n"));
    let top = icon.menu().into_iter().find_map(|entry| match entry {
        MenuItem::Standard(item) => Some((item.label, item.enabled)),
        _ => None,
    });
    assert_eq!(top, Some((said.replace('_', "__"), false)));
}

#[test]
fn the_picture_is_the_app_icon_in_the_order_the_tray_reads() {
    let drawn = picture(Status::Idle);
    assert_eq!((drawn.width, drawn.height, drawn.data.len()), (32, 32, 4096));
    assert_eq!(drawn.data.get((5 * 32 + 16) * 4..(5 * 32 + 17) * 4), Some(&[255, 69, 39, 160][..]));
    assert_ne!(picture(Status::Failed).data, drawn.data, "red when a check failed");
}
