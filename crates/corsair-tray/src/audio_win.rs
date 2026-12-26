//! Sidetone of USB (wired) VOID headsets through the Windows DeviceTopology API.
#![allow(unsafe_code, dead_code)]

use std::ffi::c_void;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::core::{Interface, PWSTR, Result};

/// A volume or mute control found in the render topology.
pub struct Control {
    pub name: String,
    pub id: u32,
    /// True when the control sits on a hardware input mixed into the output.
    pub sidetone: bool,
    pub volume: Option<IAudioVolumeLevel>,
    pub mute: Option<IAudioMute>,
}

fn take(p: PWSTR) -> String {
    unsafe {
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const c_void));
        s
    }
}

fn activate<T: Interface>(part: &IPart) -> Option<T> {
    let mut raw: *mut c_void = std::ptr::null_mut();
    unsafe {
        part.Activate(CLSCTX_ALL.0, &T::IID, Some(&mut raw)).ok()?;
        (!raw.is_null()).then(|| T::from_raw(raw))
    }
}

/// Walk upstream from the output. `branch` holds the controls met since the last mixer.
fn walk(part: &IPart, mixed: bool, mut branch: Vec<Control>, out: &mut Vec<Control>, depth: u8) {
    let volume = activate::<IAudioVolumeLevel>(part);
    let mute = activate::<IAudioMute>(part);
    if volume.is_some() || mute.is_some() {
        unsafe {
            branch.push(Control {
                name: part.GetName().map(take).unwrap_or_default(),
                id: part.GetLocalId().unwrap_or_default(),
                sidetone: false,
                volume,
                mute,
            });
        }
    }
    let parents: Vec<IPart> = unsafe {
        part.EnumPartsIncoming()
            .and_then(|list| (0..list.GetCount()?).map(|i| list.GetPart(i)).collect())
            .unwrap_or_default()
    };
    if parents.is_empty() || depth > 32 {
        let hardware = part
            .cast::<IConnector>()
            .and_then(|c| unsafe { c.GetType() })
            .is_ok_and(|t| t != ConnectorType::Software_IO);
        for mut c in branch {
            c.sidetone = mixed && hardware;
            out.push(c);
        }
    } else if parents.len() == 1 {
        walk(&parents[0], mixed, branch, out, depth + 1);
    } else {
        // Controls after the mixer affect all sound, never the sidetone alone.
        out.append(&mut branch);
        for p in &parents {
            walk(p, true, Vec::new(), out, depth + 1);
        }
    }
}

/// All controls of the first active output whose name contains "VOID".
pub fn controls() -> Result<Vec<Control>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let list = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for i in 0..list.GetCount()? {
            let device = list.Item(i)?;
            let store = device.OpenPropertyStore(STGM_READ)?;
            let name = store.GetValue(&PKEY_Device_FriendlyName)?.to_string();
            if !name.contains("VOID") {
                continue;
            }
            let topology: IDeviceTopology = device.Activate(CLSCTX_ALL, None)?;
            let adapter = topology.GetConnector(0)?.GetConnectedTo()?;
            let mut out = Vec::new();
            walk(&adapter.cast::<IPart>()?, false, Vec::new(), &mut out, 0);
            return Ok(out);
        }
    }
    Ok(Vec::new())
}

/// Mute or unmute the sidetone, optionally setting its level (0-100 % of the dB range).
/// Returns how many controls were changed.
pub fn set_sidetone(enabled: bool, percent: Option<u8>) -> Result<usize> {
    let mut changed = 0;
    for c in controls()?.iter().filter(|c| c.sidetone) {
        unsafe {
            if let Some(m) = &c.mute {
                m.SetMute(!enabled, None)?;
                changed += 1;
            }
            if let (Some(v), Some(p)) = (&c.volume, percent) {
                let (mut min, mut max, mut step) = (0.0, 0.0, 0.0);
                v.GetLevelRange(0, &mut min, &mut max, &mut step)?;
                let db = min + (max - min) * f32::from(p.min(100)) / 100.0;
                v.SetLevelUniform(db, None)?;
                changed += 1;
            }
        }
    }
    Ok(changed)
}
