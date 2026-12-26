//! Tray for USB VOID headsets: no battery, LEDs or sleep, and no HID writes.

use muda::{CheckMenuItem, Menu, MenuEvent, MenuItem};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::TrayIconBuilder;

use crate::{audio_win, icon, settings::Settings};

const PIDS: [u16; 4] = [0x0A52, 0x0A53, 0x0A56, 0x0A57];

pub fn present() -> bool {
    hidapi::HidApi::new().is_ok_and(|api| {
        api.device_list()
            .any(|d| d.vendor_id() == 0x1B1C && PIDS.contains(&d.product_id()))
    })
}

fn apply(enabled: bool) -> bool {
    match audio_win::set_sidetone(enabled, None) {
        Ok(n) => n > 0,
        Err(e) => {
            tracing::warn!("sidetone: {e}");
            false
        }
    }
}

pub fn run() -> anyhow::Result<()> {
    let mut settings = Settings::load();
    let available = apply(settings.sidetone);
    let label = if available {
        "Sidetone"
    } else {
        "Sidetone (introuvable)"
    };
    let sidetone = CheckMenuItem::new(label, available, settings.sidetone, None);
    let quit = MenuItem::new("Quitter", true, None);
    let menu = Menu::new();
    menu.append(&sidetone)?;
    menu.append(&quit)?;

    let event_loop = EventLoopBuilder::new().build();
    let tray = TrayIconBuilder::new()
        .with_icon(icon::solid_icon()?)
        .with_menu(Box::new(menu))
        .with_tooltip("Corsair Headset (USB)")
        .build()?;

    event_loop.run(move |_, _, control_flow| {
        let _keep_alive = &tray;
        *control_flow = ControlFlow::Wait;
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == *quit.id() {
                *control_flow = ControlFlow::Exit;
            } else if ev.id == *sidetone.id() {
                settings.sidetone = sidetone.is_checked();
                apply(settings.sidetone);
                settings.save();
            }
        }
    })
}
