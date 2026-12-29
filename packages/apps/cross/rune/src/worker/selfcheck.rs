//! Headless platform validation: volume/brightness round-trips, run by the
//! `--self-check` binary flag. Writes probe and restore the original value.

use crate::platform::{Control, PlatformControl};

pub fn self_check() -> i32 {
    let mut failed = 0;
    let mut control = PlatformControl::default();

    let volume = control.volume_master();
    match volume {
        Ok(value) => {
            println!("[check] volume-read PASS {value:.2}");
            let restored = value;
            let probe = if value > 0.5 {
                value - 0.02
            } else {
                value + 0.02
            };
            let write = control
                .set_volume_master(probe)
                .and_then(|()| control.volume_master())
                .map(|after| (after - probe).abs() < 0.02);
            let _ = control.set_volume_master(restored);
            let ok = write.unwrap_or(false);
            println!(
                "[check] volume-write {} (restored)",
                if ok { "PASS" } else { "FAIL" }
            );
            if !ok {
                failed += 1;
            }
        }
        Err(error) => {
            println!("[check] volume-read FAIL {error}");
            failed += 1;
        }
    }

    match control.brightness() {
        Ok(value) => {
            println!("[check] brightness-read PASS {value:.2}");
            let probe = if value > 0.5 {
                value - 0.02
            } else {
                value + 0.02
            };
            let write = control
                .set_brightness(probe)
                .and_then(|()| control.brightness())
                .map(|after| (after - probe).abs() < 0.05);
            let _ = control.set_brightness(value);
            let ok = write.unwrap_or(false);
            println!(
                "[check] brightness-write {} (restored)",
                if ok { "PASS" } else { "FAIL" }
            );
            if !ok {
                failed += 1;
            }
        }
        Err(error) => {
            println!("[check] brightness-read FAIL {error}");
            failed += 1;
        }
    }

    match control.output_info() {
        Ok(info) => println!(
            "[check] output-info PASS {} headphones={}",
            info.name, info.headphones
        ),
        Err(error) => {
            println!("[check] output-info FAIL {error}");
            failed += 1;
        }
    }

    println!("[check] done, {failed} failed");
    i32::from(failed > 0)
}
