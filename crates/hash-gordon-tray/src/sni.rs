use std::path::PathBuf;
use std::sync::mpsc::SyncSender;
use std::thread;

use hash_gordon::{Desk, Event, Status, app_pixels, follow, status};
use ksni::blocking::{Handle, TrayMethods as _};
use ksni::menu::{CheckmarkItem, StandardItem};
use ksni::{MenuItem, Tray};

use crate::Refresh;

const SIDE: u8 = 32;

struct Icon {
    events: SyncSender<Event>,
    paused: bool,
    autostart: bool,
    status: Status,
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
        let shown = if self.paused { Status::Paused } else { self.status };
        vec![picture(shown)]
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

fn picture(status: Status) -> ksni::Icon {
    let argb = |[red, green, blue, alpha]: [u8; 4]| [alpha, red, green, blue];
    let data = app_pixels(SIDE, status).into_iter().flat_map(argb).collect();
    ksni::Icon { width: SIDE.into(), height: SIDE.into(), data }
}

pub(crate) fn show(
    desk: &Desk,
    events: SyncSender<Event>,
    waiting: bool,
) -> Result<Refresh, ksni::Error> {
    let autostart = desk.autostarts(&|name| std::env::var_os(name));
    let status = status(&desk.history);
    let icon = Icon { events, paused: desk.paused(), autostart, status };
    let handle = icon.assume_sni_available(waiting).spawn()?;
    watched(handle.clone(), desk.history.clone());
    let desk = desk.clone();
    Ok(Box::new(move || refresh(&handle, &desk)))
}

// WHY: a check changes what the icon shows with no click to say so
fn watched(handle: Handle<Icon>, history: PathBuf) {
    thread::spawn(move || {
        follow(&history, &mut |now| handle.update(|icon| icon.status = now).is_some());
    });
}

fn refresh(handle: &Handle<Icon>, desk: &Desk) {
    let (paused, autostart) = (desk.paused(), desk.autostarts(&|name| std::env::var_os(name)));
    handle.update(|icon| (icon.paused, icon.autostart) = (paused, autostart));
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests {
    use std::sync::mpsc::sync_channel;

    use hash_gordon::{Event, Status};
    use ksni::{MenuItem, Tray as _};

    use super::{Icon, picture};

    #[test]
    fn every_menu_entry_sends_its_event() {
        let (events, heard) = sync_channel(crate::EVENTS);
        let mut icon = Icon { events, paused: true, autostart: false, status: Status::Idle };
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
        let icon = Icon { events, paused: true, autostart: false, status: Status::Idle };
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
    fn the_picture_is_the_app_icon_in_the_order_the_tray_reads() {
        let drawn = picture(Status::Idle);
        assert_eq!((drawn.width, drawn.height, drawn.data.len()), (32, 32, 4096));
        assert_eq!(
            drawn.data.get((5 * 32 + 16) * 4..(5 * 32 + 17) * 4),
            Some(&[255, 69, 39, 160][..])
        );
        assert_ne!(picture(Status::Failed).data, drawn.data, "red when a check failed");
    }
}
