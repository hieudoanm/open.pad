#[cfg(target_os = "macos")]
fn main() {
    for device in multitouch::Device::all() {
        println!(
            "dims={:?} family={:?}",
            device.sensor_surface_dimensions(),
            device.family_id(),
        );
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("probe requires macOS multitouch hardware");
}
