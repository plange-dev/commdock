use crate::site::Account;
use std::{fs, io, path::PathBuf};

fn config() -> PathBuf { dirs::config_dir().unwrap_or_else(|| ".".into()) }
pub fn account() -> Account {
    match fs::read_to_string(config().join("commdock/konto")).as_deref().map(str::trim) {
        Ok("privat") => Account::Personal,
        _ => Account::Work,
    }
}
pub fn set_account(a: Account) -> io::Result<()> {
    fs::create_dir_all(config().join("commdock"))?;
    fs::write(config().join("commdock/konto"), a.key())
}
/// Jedes Konto bekommt ein eigenes Browserprofil, getrennt vom normalen Browser.
pub fn profile(a: Account) -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| ".".into()).join("commdock").join(a.key())
}
fn entry() -> PathBuf { config().join("autostart/commdock.desktop") }
pub fn autostart() -> bool { entry().is_file() }
pub fn set_autostart(on: bool) -> io::Result<()> {
    if !on { return fs::remove_file(entry()); }
    let exe = std::env::current_exe()?.display().to_string();
    // Anfuehrungszeichen-Regeln der Desktop-Entry-Spezifikation.
    let mut q = String::new();
    for c in exe.chars() {
        match c { '"' | '`' | '$' => { q.push_str("\\\\"); q.push(c) } '\\' => q.push_str("\\\\\\\\"), '%' => q.push_str("%%"), c => q.push(c) }
    }
    fs::create_dir_all(config().join("autostart"))?;
    fs::write(entry(), format!("[Desktop Entry]\nType=Application\nName=CommDock\nIcon=commdock\nExec=\"{q}\" --hidden\n"))
}
