use std::sync::mpsc::SyncSender;

use hash_gordon::{Desk, Event};
use ksni::blocking::{Handle, TrayMethods as _};
use ksni::menu::{CheckmarkItem, StandardItem};
use ksni::{MenuItem, Tray};

use crate::Refresh;

const SIDE: i32 = 32;

struct Icon {
    events: SyncSender<Event>,
    paused: bool,
    autostart: bool,
}

impl Icon {
    fn send(&self, event: Event) {
        // WHY: a click that finds the queue full, or the program ending, is dropped
        self.events.try_send(event).unwrap_or_default();
    }

    fn item(label: &str, event: Event) -> MenuItem<Self> {
        let activate = Box::new(move |icon: &mut Self, _| icon.send(event));
        StandardItem { label: label.to_owned(), activate, ..StandardItem::default() }.into()
    }

    fn check(label: &str, checked: bool, event: Event) -> MenuItem<Self> {
        let activate = Box::new(move |icon: &mut Self, _| icon.send(event));
        let label = label.to_owned();
        CheckmarkItem { label, checked, activate, ..CheckmarkItem::default() }.into()
    }
}

impl Tray for Icon {
    fn id(&self) -> String {
        "hash-gordon".to_owned()
    }

    fn title(&self) -> String {
        if self.paused { "Hash Gordon (paused)" } else { "Hash Gordon" }.to_owned()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![picture(self.paused)]
    }

    fn activate(&mut self, _: i32, _: i32, _: Option<String>) {
        self.send(Event::Settings);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut menu = Self::actions();
        menu.extend(self.switches());
        menu.extend([MenuItem::Separator, Self::item("Quit", Event::Quit)]);
        menu
    }
}

impl Icon {
    fn actions() -> Vec<MenuItem<Self>> {
        let settings = Self::item("Settings...", Event::Settings);
        let log = Self::item("Open log", Event::Log);
        vec![settings, log, Self::item("Scan all downloads", Event::Scan), MenuItem::Separator]
    }

    fn switches(&self) -> [MenuItem<Self>; 2] {
        let pause = Self::check("Pause", self.paused, Event::Pause);
        [pause, Self::check("Start at login", self.autostart, Event::Autostart)]
    }
}

const CLEAR: [u8; 4] = [0, 0, 0, 0];

fn pixel(x: i32, y: i32, paused: bool) -> [u8; 4] {
    let (across, down) = (2 * x + 1 - SIDE, 2 * y + 1 - SIDE);
    let inside = across * across + down * down <= SIDE * SIDE;
    let face = if ticked(x, y) { [255; 4] } else { disc(paused) };
    if inside { face } else { CLEAR }
}

fn ticked(x: i32, y: i32) -> bool {
    (8..=24).contains(&x) && y == (x + 8).min(36 - x)
}

const fn disc(paused: bool) -> [u8; 4] {
    if paused { [255, 128, 128, 128] } else { [255, 30, 90, 160] }
}

fn picture(paused: bool) -> ksni::Icon {
    let rows = (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| pixel(x, y, paused)));
    ksni::Icon { width: SIDE, height: SIDE, data: rows.flatten().collect() }
}

pub(crate) fn show(
    desk: &Desk,
    events: SyncSender<Event>,
    waiting: bool,
) -> Result<Refresh, ksni::Error> {
    let autostart = desk.autostarts(&|name| std::env::var_os(name));
    let icon = Icon { events, paused: desk.paused(), autostart };
    let handle = icon.assume_sni_available(waiting).spawn()?;
    let desk = desk.clone();
    Ok(Box::new(move || refresh(&handle, &desk)))
}

fn refresh(handle: &Handle<Icon>, desk: &Desk) {
    let (paused, autostart) = (desk.paused(), desk.autostarts(&|name| std::env::var_os(name)));
    handle.update(|icon| (icon.paused, icon.autostart) = (paused, autostart));
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests {
    use std::sync::mpsc::sync_channel;

    use hash_gordon::Event;
    use ksni::{MenuItem, Tray as _};

    use super::{Icon, picture, pixel};

    #[test]
    fn every_menu_entry_sends_its_event() {
        let (events, heard) = sync_channel(crate::EVENTS);
        let mut icon = Icon { events, paused: true, autostart: false };
        for entry in icon.menu() {
            match entry {
                MenuItem::Standard(item) => (item.activate)(&mut icon, None),
                MenuItem::Checkmark(item) => (item.activate)(&mut icon, None),
                _ => {}
            }
        }
        icon.activate(0, 0, None);
        let labels: Vec<String> = icon
            .menu()
            .into_iter()
            .filter_map(|entry| match entry {
                MenuItem::Standard(item) => Some(item.label),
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
        let icon = Icon { events, paused: true, autostart: false };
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
            Some(picture(true).data)
        );
    }

    #[test]
    fn the_picture_is_a_ticked_disc_greyed_when_paused() {
        assert_eq!(pixel(0, 0, false), [0, 0, 0, 0], "corner");
        assert_eq!(pixel(16, 2, false), [255, 30, 90, 160], "disc");
        assert_eq!(pixel(16, 2, true), [255, 128, 128, 128], "paused");
        for (x, y) in [(8, 16), (13, 21), (14, 22), (24, 12)] {
            assert_eq!(pixel(x, y, true), [255, 255, 255, 255], "tick at {x},{y}");
        }
        for (x, y) in [(7, 15), (25, 11), (14, 21)] {
            assert_eq!(pixel(x, y, false), [255, 30, 90, 160], "beside the tick at {x},{y}");
        }
        let drawn = picture(false);
        let round = drawn.data.chunks(4).filter(|dot| dot.first() == Some(&255)).count();
        assert_eq!(round, 812, "the disc is round and centred");
        assert_eq!((drawn.width, drawn.height, drawn.data.len()), (32, 32, 4096));
    }
}
