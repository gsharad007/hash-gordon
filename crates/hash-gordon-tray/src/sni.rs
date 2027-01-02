use std::path::PathBuf;
use std::sync::mpsc::SyncSender;
use std::thread;

use hash_gordon::{Desk, Event, Overview, Status, app_pixels, follow, overview};
use ksni::blocking::{Handle, TrayMethods as _};
use ksni::menu::{CheckmarkItem, StandardItem};
use ksni::{MenuItem, Tray};

use crate::Refresh;

const SIDE: u8 = 32;

struct Icon {
    events: SyncSender<Event>,
    paused: bool,
    autostart: bool,
    seen: Overview,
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
        vec![picture(self.shown().status)]
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        let seen = self.shown();
        let description = [seen.headline(), seen.recent.join("\n")].join("\n");
        ksni::ToolTip { title: "Hash Gordon".to_owned(), description, ..ksni::ToolTip::default() }
    }

    fn activate(&mut self, _: i32, _: i32, _: Option<String>) {
        self.send(Event::Settings);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut menu = self.said();
        menu.extend(Self::actions());
        menu.extend(self.switches());
        menu.extend([MenuItem::Separator, Self::item("Quit", Event::Quit)]);
        menu
    }
}

impl Icon {
    // WHY: a pause shows at the click that makes it, ahead of the next look at the files
    fn shown(&self) -> Overview {
        let seen = self.seen.clone();
        if self.paused { seen.instead(Status::Paused) } else { seen }
    }

    // WHY: '_' in a menu entry underlines the next letter, and a file name may hold one
    fn said(&self) -> Vec<MenuItem<Self>> {
        let seen = self.shown();
        let lines = std::iter::once(seen.headline()).chain(seen.recent);
        let line = |text: String| {
            let label = text.replace('_', "__");
            StandardItem { label, enabled: false, ..StandardItem::default() }.into()
        };
        lines.map(line).chain([MenuItem::Separator]).collect()
    }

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
    let seen = overview(&desk.history);
    let icon = Icon { events, paused: desk.paused(), autostart, seen };
    let handle = icon.assume_sni_available(waiting).spawn()?;
    watched(handle.clone(), desk.history.clone());
    let desk = desk.clone();
    Ok(Box::new(move || refresh(&handle, &desk)))
}

// WHY: a check changes what the icon shows with no click to say so
fn watched(handle: Handle<Icon>, history: PathBuf) {
    thread::spawn(move || {
        follow(&history, &mut |_| {
            let seen = overview(&history);
            handle.update(|icon| icon.seen = seen).is_some()
        });
    });
}

fn refresh(handle: &Handle<Icon>, desk: &Desk) {
    let (paused, autostart) = (desk.paused(), desk.autostarts(&|name| std::env::var_os(name)));
    handle.update(|icon| (icon.paused, icon.autostart) = (paused, autostart));
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
