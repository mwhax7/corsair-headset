//! `corsair-sidetone` lists the controls; `corsair-sidetone on [0-100]` or `off` sets them.
#[cfg(windows)]
#[path = "../audio_win.rs"]
mod audio_win;

#[cfg(windows)]
fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some(cmd @ ("on" | "off")) => {
            let percent = args.next().map(|p| p.parse()).transpose()?;
            let n = audio_win::set_sidetone(cmd == "on", percent)?;
            println!("{n} réglage(s) modifié(s)");
        }
        _ => {
            let controls = audio_win::controls()?;
            println!("{} réglage(s) trouvé(s)", controls.len());
            for c in controls {
                print!("id={} nom={:?} sidetone={}", c.id, c.name, c.sidetone);
                // SAFETY: read-only COM getters on live interfaces.
                #[allow(unsafe_code)]
                unsafe {
                    if let Some(v) = &c.volume {
                        let (mut min, mut max, mut step) = (0.0, 0.0, 0.0);
                        v.GetLevelRange(0, &mut min, &mut max, &mut step)?;
                        print!(" volume={:.1} dB [{min:.1}; {max:.1}]", v.GetLevel(0)?);
                    }
                    if let Some(m) = &c.mute {
                        print!(" muet={}", m.GetMute()?.as_bool());
                    }
                }
                println!();
            }
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows uniquement");
}
