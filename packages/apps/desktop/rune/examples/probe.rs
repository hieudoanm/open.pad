fn main() {
    for device in multitouch::Device::all() {
        println!(
            "dims={:?} family={:?}",
            device.sensor_surface_dimensions(),
            device.family_id(),
        );
    }
}
