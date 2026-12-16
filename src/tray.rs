//! Tray-Symbol (StatusNotifierItem). Ubuntu zeigt es ueber die vorinstallierte AppIndicator-Erweiterung.
use crate::{Cmd, site::Account};
use ksni::{MenuItem, ToolTip, menu::*};
use std::sync::mpsc::Sender;

pub struct Tray { pub tx: Sender<Cmd>, pub unread: u32, pub account: Account, pub autostart: bool, pub visible: bool }

impl Tray {
    fn send(&self, c: Cmd) { let _ = self.tx.send(c); }
}

impl ksni::Tray for Tray {
    fn id(&self) -> String { "commdock".into() }
    fn title(&self) -> String { "CommDock".into() }
    fn category(&self) -> ksni::Category { ksni::Category::Communications }
    fn icon_pixmap(&self) -> Vec<ksni::Icon> { [22, 32, 48, 64].map(|s| icon(s, self.unread > 0)).into() }
    fn tool_tip(&self) -> ToolTip { ToolTip { title: "CommDock".into(), description: status(self.unread), ..Default::default() } }
    fn activate(&mut self, _: i32, _: i32) { self.send(Cmd::Toggle); }
    fn menu(&self) -> Vec<MenuItem<Self>> {
        let pick = |a: Account| if a == Account::Work { 0 } else { 1 };
        vec![
            StandardItem { label: status(self.unread), enabled: false, ..Default::default() }.into(),
            StandardItem { label: if self.visible { "In den Tray" } else { "Öffnen" }.into(), activate: Box::new(|t: &mut Self| t.send(if t.visible { Cmd::Hide } else { Cmd::Show })), ..Default::default() }.into(),
            MenuItem::Separator,
            RadioGroup {
                selected: pick(self.account),
                select: Box::new(|t: &mut Self, i| t.send(Cmd::Account(if i == 0 { Account::Work } else { Account::Personal }))),
                options: vec![
                    RadioItem { label: "Arbeit oder Schule".into(), ..Default::default() },
                    RadioItem { label: "Privates Konto".into(), ..Default::default() },
                ],
            }.into(),
            MenuItem::Separator,
            CheckmarkItem { label: "Beim Anmelden starten".into(), checked: self.autostart, activate: Box::new(|t: &mut Self| t.send(Cmd::Autostart(!t.autostart))), ..Default::default() }.into(),
            StandardItem { label: "Neu laden".into(), activate: Box::new(|t: &mut Self| t.send(Cmd::Reload)), ..Default::default() }.into(),
            StandardItem { label: "Beenden".into(), activate: Box::new(|t: &mut Self| t.send(Cmd::Quit)), ..Default::default() }.into(),
        ]
    }
}

fn status(n: u32) -> String {
    match n { 0 => "Nichts Ungelesenes".into(), 1 => "1 ungelesen".into(), n => format!("{n} ungelesen") }
}

/// Zeichnet das eigene Symbol: ein Fenster mit tiefstehender Sonne, bei Neuem mit rotem Punkt.
fn icon(size: i32, dot: bool) -> ksni::Icon {
    const N: i32 = 4;
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (mut sum, mut a) = ([0u32; 3], 0u32);
            for i in 0..N * N {
                let f = |v: i32, s: i32| (v as f32 + (s as f32 + 0.5) / N as f32) / size as f32 * 64.0;
                if let Some(c) = pixel(f(x, i % N), f(y, i / N), dot) {
                    for k in 0..3 { sum[k] += c[k] as u32; }
                    a += 1;
                }
            }
            data.push((a * 255 / (N * N) as u32) as u8);
            data.extend(sum.map(|c| if a > 0 { (c / a) as u8 } else { 0 }));
        }
    }
    ksni::Icon { width: size, height: size, data }
}

fn pixel(x: f32, y: f32, dot: bool) -> Option<[u8; 3]> {
    let circle = |cx: f32, cy: f32, r: f32| (x - cx).powi(2) + (y - cy).powi(2) < r * r;
    let round = |inset: f32, r: f32| {
        let d = |v: f32| ((v - 32.0).abs() - (32.0 - inset - r)).max(0.0);
        d(x).powi(2) + d(y).powi(2) < r * r
    };
    if dot {
        if circle(50.0, 14.0, 12.0) { return Some([229, 57, 53]); }
        if circle(50.0, 14.0, 15.0) { return None; }
    }
    if !round(4.0, 14.0) { return None; }
    if !round(10.0, 9.0) || (x - 32.0).abs() < 2.5 { return Some([245, 238, 222]); }
    if y > 42.0 { return Some([24, 78, 99]); }
    if circle(32.0, 42.0, 13.0) { return Some([255, 190, 70]); }
    Some([226, 106, 74])
}

#[cfg(test)]
mod tests {
    #[test]
    fn icon_has_dot_only_when_unread() {
        let (a, b) = (super::icon(32, false), super::icon(32, true));
        assert_eq!(a.data.len(), 32 * 32 * 4);
        let i = (7 * 32 + 25) * 4;
        assert_ne!(a.data[i..i + 4], b.data[i..i + 4]);
        assert_eq!(b.data[i..i + 4], [255, 229, 57, 53]);
    }
}
