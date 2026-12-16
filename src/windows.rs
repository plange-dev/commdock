//! Fenster finden, verstecken und holen (X11 und XWayland).
use crate::browser::CLASS;
use std::error::Error;
use x11rb::{connection::Connection, protocol::xproto::*, rust_connection::RustConnection, wrapper::ConnectionExt as _};

x11rb::atom_manager! {
    pub Atoms: AtomsCookie {
        _NET_CLIENT_LIST, _NET_WM_NAME, UTF8_STRING, _NET_ACTIVE_WINDOW, _NET_WM_STATE, _NET_WM_STATE_HIDDEN,
        _NET_WM_STATE_SKIP_TASKBAR, _NET_WM_STATE_SKIP_PAGER, _NET_CLOSE_WINDOW, WM_CHANGE_STATE,
    }
}
type Res<T> = Result<T, Box<dyn Error>>;

pub struct Windows { c: RustConnection, root: Window, a: Atoms }

impl Windows {
    pub fn connect() -> Res<Self> {
        let (c, screen) = x11rb::connect(None)?;
        let root = c.setup().roots[screen].root;
        let a = Atoms::new(&c)?.reply()?;
        Ok(Self { c, root, a })
    }
    fn list(&self, w: Window, prop: Atom) -> Res<Vec<u32>> {
        let r = self.c.get_property(false, w, prop, AtomEnum::ANY, 0, 4096)?.reply()?;
        Ok(r.value32().map(|v| v.collect()).unwrap_or_default())
    }
    /// Alle Fenster unseres Browserprofils.
    pub fn ours(&self) -> Res<Vec<Window>> {
        Ok(self.list(self.root, self.a._NET_CLIENT_LIST)?.into_iter().filter(|w| self.is_ours(*w).unwrap_or(false)).collect())
    }
    fn is_ours(&self, w: Window) -> Res<bool> {
        let r = self.c.get_property(false, w, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256)?.reply()?;
        Ok(r.value.split(|b| *b == 0).any(|p| p.eq_ignore_ascii_case(CLASS.as_bytes())))
    }
    pub fn title(&self, w: Window) -> Res<String> {
        let r = self.c.get_property(false, w, self.a._NET_WM_NAME, self.a.UTF8_STRING, 0, 1024)?.reply()?;
        Ok(String::from_utf8_lossy(&r.value).into_owned())
    }
    pub fn hidden(&self, w: Window) -> bool {
        self.list(w, self.a._NET_WM_STATE).is_ok_and(|s| s.contains(&self.a._NET_WM_STATE_HIDDEN))
    }
    pub fn active(&self, w: Window) -> bool {
        self.list(self.root, self.a._NET_ACTIVE_WINDOW).is_ok_and(|s| s.first() == Some(&w))
    }
    fn tell(&self, w: Window, kind: Atom, data: [u32; 5]) -> Res<()> {
        let e = ClientMessageEvent::new(32, w, kind, data);
        self.c.send_event(false, self.root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, e)?;
        Ok(())
    }
    fn skip_taskbar(&self, w: Window, on: bool) -> Res<()> {
        self.tell(w, self.a._NET_WM_STATE, [on as u32, self.a._NET_WM_STATE_SKIP_TASKBAR, self.a._NET_WM_STATE_SKIP_PAGER, 2, 0])
    }
    pub fn hide(&self, w: Window) -> Res<()> {
        self.skip_taskbar(w, true)?;
        self.tell(w, self.a.WM_CHANGE_STATE, [3, 0, 0, 0, 0])?;
        self.c.sync()?;
        Ok(())
    }
    pub fn show(&self, w: Window) -> Res<()> {
        self.skip_taskbar(w, false)?;
        self.tell(w, self.a._NET_ACTIVE_WINDOW, [2, 0, 0, 0, 0])?;
        self.c.sync()?;
        Ok(())
    }
    pub fn close(&self, w: Window) -> Res<()> {
        self.tell(w, self.a._NET_CLOSE_WINDOW, [0, 2, 0, 0, 0])?;
        self.c.sync()?;
        Ok(())
    }
}
