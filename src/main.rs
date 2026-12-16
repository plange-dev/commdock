mod browser;
mod settings;
mod site;
mod tray;
mod windows;

use ksni::blocking::{Handle, TrayMethods};
use site::Account;
use std::{
    collections::HashSet,
    io::{Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::PathBuf,
    process::{Child, Command, ExitCode},
    sync::{atomic::{AtomicBool, Ordering}, mpsc::{Receiver, RecvTimeoutError, Sender, channel}},
    time::{Duration, Instant},
};
use windows::Windows;

pub enum Cmd { Show, Hide, Toggle, Reload, Quit, Account(Account), Autostart(bool), Open(String) }

const HELP: &str = "commdock [--hidden] [--quit] [Besprechungslink] [-- Browser-Optionen]

  --hidden   nur im Tray starten
  --quit     laufendes Programm beenden
  --help     diese Hilfe";

static STOP: AtomicBool = AtomicBool::new(false);
extern "C" fn on_signal(_: libc::c_int) { STOP.store(true, Ordering::Relaxed); }

fn complain(text: &str) {
    eprintln!("{text}");
    let _ = Command::new("notify-send").args(["-a", "CommDock", "-i", "commdock", "CommDock", text]).status();
}

fn socket() -> PathBuf {
    let d = dirs::runtime_dir().unwrap_or_else(|| dirs::data_dir().unwrap_or_else(|| ".".into()));
    d.join("commdock.sock")
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let extra = args.iter().position(|a| a == "--").map(|i| args.split_off(i).split_off(1)).unwrap_or_default();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    let (hidden, quit) = (args.iter().any(|a| a == "--hidden"), args.iter().any(|a| a == "--quit"));
    let mut url = None;
    for a in args.iter().filter(|a| !matches!(a.as_str(), "--hidden" | "--quit")) {
        match site::link(a) {
            Some(u) => url = Some(u),
            None => { complain("Das ist kein gültiger Teams-Link."); return ExitCode::FAILURE; }
        }
    }
    // Laeuft das Programm schon, bekommt es nur den Auftrag.
    if let Ok(mut s) = UnixStream::connect(socket()) {
        let msg = if quit { "quit".into() } else if let Some(u) = url { u } else if hidden { return ExitCode::SUCCESS } else { "show".into() };
        return if s.write_all(msg.as_bytes()).is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    }
    if quit { return ExitCode::SUCCESS; }
    let Some(browser) = browser::find() else {
        complain("Bitte installiere Google Chrome oder Microsoft Edge als .deb-Paket. Das Snap-Chromium reicht nicht.");
        return ExitCode::FAILURE;
    };
    let windows = match Windows::connect() {
        Ok(w) => w,
        Err(e) => { complain(&format!("Keine Verbindung zum Desktop (X11 oder XWayland): {e}")); return ExitCode::FAILURE; }
    };
    let (tx, rx) = channel();
    let _ = std::fs::remove_file(socket());
    match UnixListener::bind(socket()) {
        Ok(l) => listen(l, tx.clone()),
        Err(e) => { complain(&format!("Start nicht möglich: {e}")); return ExitCode::FAILURE; }
    }
    unsafe {
        let h = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
        libc::signal(libc::SIGTERM, h);
        libc::signal(libc::SIGINT, h);
    }
    let mut app = App {
        browser, extra, windows, tx, account: settings::account(), procs: vec![], main: None, popups: HashSet::new(),
        pending: None, shown: !hidden, was_hidden: false, tray: None, tray_retry: Instant::now(), failures: 0, last: Default::default(),
    };
    app.connect_tray();
    app.launch();
    if let Some(u) = url { app.open_link(&u); }
    app.run(rx);
    let _ = std::fs::remove_file(socket());
    ExitCode::SUCCESS
}

fn listen(l: UnixListener, tx: Sender<Cmd>) {
    std::thread::spawn(move || for s in l.incoming().flatten() {
        let _ = s.set_read_timeout(Some(Duration::from_secs(1)));
        let mut t = String::new();
        if s.take(10_000).read_to_string(&mut t).is_err() { continue; }
        let c = match t.as_str() { "show" => Cmd::Show, "quit" => Cmd::Quit, u => match site::link(u) { Some(u) => Cmd::Open(u), None => continue } };
        if tx.send(c).is_err() { return; }
    });
}

struct App {
    browser: PathBuf,
    extra: Vec<String>,
    windows: Windows,
    tx: Sender<Cmd>,
    account: Account,
    /// Alle gestarteten Browserprozesse. Laeuft schon einer, reichen weitere nur ihr Fenster weiter und enden.
    procs: Vec<Child>,
    main: Option<u32>,
    popups: HashSet<u32>,
    /// Seit wann auf das Hauptfenster gewartet wird.
    pending: Option<Instant>,
    shown: bool,
    /// Das Verstecken ist beim Fenstermanager angekommen.
    was_hidden: bool,
    tray: Option<Handle<tray::Tray>>,
    tray_retry: Instant,
    failures: u32,
    last: std::cell::Cell<Option<(u32, bool, Account, bool)>>,
}

impl App {
    fn home(&self) -> String {
        #[cfg(debug_assertions)]
        if let Ok(u) = std::env::var("COMMDOCK_TEST_URL") { return u; }
        self.account.home().into()
    }

    /// Beim Anmelden kann das Tray spaeter bereit sein als wir, daher wird es wiederholt versucht.
    fn connect_tray(&mut self) {
        if self.tray.as_ref().is_some_and(|t| !t.is_closed()) || Instant::now() < self.tray_retry { return; }
        self.tray_retry = Instant::now() + Duration::from_secs(5);
        let t = tray::Tray { tx: self.tx.clone(), unread: 0, account: self.account, autostart: settings::autostart(), visible: self.shown };
        self.tray = t.spawn().ok();
        self.last.set(None);
    }

    fn launch(&mut self) {
        match browser::open(&self.browser, &settings::profile(self.account), &self.home(), &self.extra) {
            Ok(c) => {
                self.procs.push(c);
                self.pending = Some(Instant::now());
            }
            Err(e) => { complain(&format!("Der Browser startet nicht: {e}")); STOP.store(true, Ordering::Relaxed); }
        }
    }

    /// Links oeffnen in einem zweiten Fenster, damit ein laufender Anruf nicht abbricht.
    fn open_link(&mut self, url: &str) {
        // Erst muss das Hauptfenster stehen, sonst waeren beide nicht zu unterscheiden.
        if self.pending.is_some() {
            let (tx, url) = (self.tx.clone(), url.to_string());
            std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(500)); let _ = tx.send(Cmd::Open(url)); });
            return;
        }
        match browser::open(&self.browser, &settings::profile(self.account), url, &self.extra) {
            Ok(c) => self.procs.push(c),
            Err(e) => complain(&format!("Der Link ließ sich nicht öffnen: {e}")),
        }
    }

    fn set_shown(&mut self, on: bool) {
        self.shown = on;
        self.was_hidden = false;
        if let Some(w) = self.main {
            let r = if on { self.windows.show(w) } else { self.windows.hide(w) };
            if let Err(e) = r { eprintln!("Fenster: {e}"); }
        }
    }

    /// Wartet, bis alle Browserprozesse beendet sind.
    fn wait_gone(&mut self, limit: Duration) -> bool {
        let end = Instant::now() + limit;
        loop {
            self.procs.retain_mut(|c| matches!(c.try_wait(), Ok(None)));
            if self.procs.is_empty() || Instant::now() > end { return self.procs.is_empty(); }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn stop_browser(&mut self) {
        for w in self.windows.ours().unwrap_or_default() { let _ = self.windows.close(w); }
        if !self.wait_gone(Duration::from_secs(4)) {
            // SIGTERM laesst den Browser seine Daten noch sauber speichern.
            for c in &self.procs { unsafe { libc::kill(c.id() as i32, libc::SIGTERM); } }
            self.wait_gone(Duration::from_secs(5));
        }
        // Alte Fenster muessen aus der Liste sein, sonst hielten wir sie fuer das neue.
        for _ in 0..20 {
            if self.windows.ours().is_ok_and(|w| w.is_empty()) { break; }
            std::thread::sleep(Duration::from_millis(100));
        }
        self.main = None;
        self.popups.clear();
        self.pending = None;
    }

    fn handle(&mut self, c: Cmd) {
        match c {
            Cmd::Show => self.set_shown(true),
            Cmd::Hide => self.set_shown(false),
            Cmd::Toggle => {
                let front = self.main.is_some_and(|w| self.windows.active(w) && !self.windows.hidden(w));
                self.set_shown(!front);
            }
            Cmd::Reload => { self.stop_browser(); self.shown = true; self.launch(); }
            Cmd::Account(a) => if a != self.account {
                if let Err(e) = settings::set_account(a) { complain(&format!("Kontowahl nicht gespeichert: {e}")); }
                self.stop_browser();
                self.account = a;
                self.shown = true;
                self.launch();
            },
            Cmd::Autostart(on) => if let Err(e) = settings::set_autostart(on) { complain(&format!("Autostart nicht geändert: {e}")); },
            Cmd::Open(u) => self.open_link(&u),
            Cmd::Quit => STOP.store(true, Ordering::Relaxed),
        }
    }

    /// Gleicht den bekannten Zustand mit den echten Fenstern ab.
    fn watch(&mut self) {
        self.procs.retain_mut(|c| matches!(c.try_wait(), Ok(None)));
        let Ok(now) = self.windows.ours() else {
            complain("Die Verbindung zum Desktop ist abgebrochen.");
            STOP.store(true, Ordering::Relaxed);
            return;
        };
        self.popups.retain(|w| now.contains(w));
        if self.main.is_some_and(|w| !now.contains(&w)) {
            self.main = None;
            if self.tray.is_none() {
                // Ohne Tray kaeme man an ein verstecktes Fenster nicht mehr heran.
                STOP.store(true, Ordering::Relaxed);
                return;
            }
            // Geschlossen heisst: ab in den Tray. Die Seite laedt im Hintergrund neu und bleibt erreichbar.
            self.shown = false;
            self.launch();
        }
        for w in now {
            if Some(w) == self.main || self.popups.contains(&w) { continue; }
            if self.main.is_none() && self.pending.take().is_some() {
                self.main = Some(w);
                self.failures = 0;
                if !self.shown { self.set_shown(false); }
            } else {
                self.popups.insert(w);
            }
        }
        if self.pending.is_some_and(|t| t.elapsed() > Duration::from_secs(if self.procs.is_empty() { 4 } else { 40 })) {
            self.pending = None;
            self.failures += 1;
            if self.failures < 3 { self.launch(); } else {
                complain("Der Browser öffnet kein Fenster.");
                STOP.store(true, Ordering::Relaxed);
            }
        }
        if let Some(w) = self.main {
            let hidden = self.windows.hidden(w);
            // Wurde das Fenster am Tray vorbei geholt, zaehlt das auch.
            if hidden { self.was_hidden = !self.shown; }
            else if self.was_hidden && self.windows.active(w) { self.set_shown(true); }
        }
    }

    fn update_tray(&self) {
        let Some(t) = &self.tray else { return };
        let unread = self.main.and_then(|w| self.windows.title(w).ok()).map_or(0, |t| site::unread(&t));
        let visible = self.shown && self.main.is_some_and(|w| !self.windows.hidden(w));
        let (account, autostart) = (self.account, settings::autostart());
        // Nur echte Aenderungen melden, sonst flackert das Menue.
        let state = (unread, visible, account, autostart);
        if self.last.replace(Some(state)) == Some(state) { return; }
        t.update(|t| (t.unread, t.visible, t.account, t.autostart) = state);
    }

    fn run(&mut self, rx: Receiver<Cmd>) {
        while !STOP.load(Ordering::Relaxed) {
            match rx.recv_timeout(Duration::from_millis(400)) {
                Ok(c) => self.handle(c),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            self.connect_tray();
            if !STOP.load(Ordering::Relaxed) { self.watch(); }
            self.update_tray();
        }
        self.stop_browser();
        if let Some(t) = self.tray.take() { t.shutdown().wait(); }
    }
}
