//! Battery notifications via platform-native alerts.
//!
//! Uses macOS notifications or Windows toast notifications depending on the
//! target platform.

#[cfg(target_os = "macos")]
use std::process::Command;

const WARNING_THRESHOLD: u8 = 15;
const CRITICAL_THRESHOLD: u8 = 5;

/// Tracks which battery alerts have been shown to avoid spam.
pub struct BatteryNotifier {
    warned_15: bool,
    warned_5: bool,
    last_battery: u8,
}

impl BatteryNotifier {
    pub fn new() -> Self {
        Self {
            warned_15: false,
            warned_5: false,
            last_battery: 100,
        }
    }

    pub fn check(&mut self, battery: u8) {
        if battery > WARNING_THRESHOLD + 5 {
            self.warned_15 = false;
        }
        if battery > CRITICAL_THRESHOLD + 5 {
            self.warned_5 = false;
        }

        if battery <= WARNING_THRESHOLD && self.last_battery > WARNING_THRESHOLD && !self.warned_15
        {
            self.warned_15 = true;
            send_notification(
                "Battery Low",
                &format!("Headset battery at {battery}%. Consider charging."),
            );
        }

        if battery <= CRITICAL_THRESHOLD && self.last_battery > CRITICAL_THRESHOLD && !self.warned_5
        {
            self.warned_5 = true;
            send_notification(
                "Battery Critical",
                &format!("Headset battery at {battery}%! Charge soon."),
            );
        }

        self.last_battery = battery;
    }
}

#[cfg(target_os = "macos")]
fn escape_applescript(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn send_notification(title: &str, message: &str) {
    #[cfg(target_os = "macos")]
    {
        let title = escape_applescript(title);
        let message = escape_applescript(message);
        let script = format!(r#"display notification "{message}" with title "{title}""#);
        if let Err(e) = Command::new("osascript").arg("-e").arg(&script).spawn() {
            tracing::warn!("Failed to send notification: {e}");
        }
    }

    #[cfg(windows)]
    {
        if let Err(e) = notify_rust::Notification::new()
            .appname("Corsair Headset")
            .summary(title)
            .body(message)
            .show()
        {
            tracing::warn!("Failed to send notification: {e}");
        }
    }

    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = (title, message);
    }
}
