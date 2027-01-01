#![doc = include_str!("../docs/targets/icon.md")]
#![cfg(target_os = "linux")]

use std::error::Error;
use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use zbus::connection::{Builder, Connection};
use zbus::proxy::{self, CacheProperties, Proxy};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ITEM: &str = "org.kde.StatusNotifierItem";
const WATCHER: &str = "org.kde.StatusNotifierWatcher";

struct Ours(Child);

impl Drop for Ours {
    fn drop(&mut self) {
        // WHY: it may have ended already, and then there is nothing to stop
        drop(self.0.kill().and_then(|()| self.0.wait()));
    }
}

struct Watcher {
    registered: Sender<String>,
    hosted: bool,
}

#[zbus::interface(name = "org.kde.StatusNotifierWatcher")]
impl Watcher {
    fn register_status_notifier_item(&self, service: String) {
        // WHY: the test that stopped listening has already ended
        drop(self.registered.send(service));
    }

    #[zbus(property)]
    const fn is_status_notifier_host_registered(&self) -> bool {
        self.hosted
    }
}

fn bus() -> Outcome<(Ours, String)> {
    let mut command = Command::new("dbus-daemon");
    command.args(["--session", "--nofork", "--print-address"]).stdout(Stdio::piped());
    let mut daemon = Ours(command.spawn()?);
    let said = daemon.0.stdout.take().ok_or("no pipe")?;
    let mut address = String::new();
    BufReader::new(said).read_line(&mut address)?;
    Ok((daemon, address.trim().to_owned()))
}

async fn desktop(address: &str) -> Outcome<(Connection, Receiver<String>)> {
    let (registered, items) = channel();
    let builder = Builder::address(address).name(WATCHER);
    let builder = builder.serve_at("/StatusNotifierWatcher", Watcher { registered, hosted: true });
    Ok((builder.build().await?, items))
}

fn tray(address: &str, folder: &Path) -> Outcome<Ours> {
    let fakes = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
    let mut command = Command::new(env!("CARGO_BIN_EXE_hash-gordon-tray"));
    command.env("DBUS_SESSION_BUS_ADDRESS", address).env("HOME", folder);
    command.env("PATH", [fakes, "/usr/bin", "/bin"].join(":"));
    command.arg("--history").arg(folder.join("history.tsv")).arg("--folder").arg(folder);
    Ok(Ours(command.spawn()?))
}

async fn title_becomes(icon: &Proxy<'_>, wanted: &str) -> String {
    let mut title = String::new();
    for _ in 0..200 {
        title = icon.get_property("Title").await.unwrap_or_default();
        if title == wanted {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    title
}

async fn icon_of(connection: &Connection, items: Receiver<String>) -> Outcome<Proxy<'static>> {
    let item = items.recv_timeout(Duration::from_secs(20))?;
    let builder = proxy::Builder::new(connection).destination(item);
    let builder = builder.path("/StatusNotifierItem").interface(ITEM);
    // WHY: the icon signals changes its own way, so a cached title would never change
    Ok(builder.cache_properties(CacheProperties::No).build().await?)
}

async fn paused_from_outside(icon: &Proxy<'_>, folder: &Path) -> Outcome<(String, String)> {
    let before = title_becomes(icon, "Hash Gordon").await;
    std::fs::write(folder.join("settings.json"), "{\"paused\":true}")?;
    icon.call_method("Activate", &(0, 0)).await?;
    Ok((before, title_becomes(icon, "Hash Gordon (paused)").await))
}

async fn picture(icon: &Proxy<'_>) -> Outcome<Vec<(i32, i32, Vec<u8>)>> {
    Ok(icon.get_property("IconPixmap").await?)
}

// WHY: a failed check has to show with no click, as the watcher only writes its log
async fn reddens(icon: &Proxy<'_>, folder: &Path) -> Outcome<bool> {
    let before = picture(icon).await?;
    // WHY: a time far ahead counts as recent, with no clock read here
    let log = format!("{}\tFAILED\t-\t1\t2\ta\n", u32::MAX);
    std::fs::write(folder.join("watch.tsv"), log)?;
    for _ in 0..200 {
        if picture(icon).await? != before {
            return Ok(true);
        }
        thread::sleep(Duration::from_millis(50));
    }
    Ok(false)
}

async fn in_time() -> Outcome<(String, String)> {
    let limit = Duration::from_secs(60);
    tokio::time::timeout(limit, titles_before_and_after_pausing()).await?
}

async fn titles_before_and_after_pausing() -> Outcome<(String, String)> {
    let folder = tempfile::tempdir()?;
    let (_daemon, address) = bus()?;
    let (connection, items) = desktop(&address).await?;
    let _tray = tray(&address, folder.path())?;
    let icon = icon_of(&connection, items).await?;
    title_becomes(&icon, "Hash Gordon").await;
    if !reddens(&icon, folder.path()).await? {
        return Err("a failed check did not change the icon".into());
    }
    paused_from_outside(&icon, folder.path()).await
}

#[test]
fn the_icon_appears_and_shows_what_has_changed() {
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build();
    let titles = runtime.map_err(Into::into).and_then(|runtime| runtime.block_on(in_time()));
    let titles = titles.map_err(|error| error.to_string());
    let expected = ("Hash Gordon".to_owned(), "Hash Gordon (paused)".to_owned());
    assert_eq!(titles, Ok(expected));
}
