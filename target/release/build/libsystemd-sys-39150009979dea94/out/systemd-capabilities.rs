extern "C" { fn sd_id128_get_machine_app_specific();
fn sd_listen_fds_with_names();
fn sd_bus_get_n_queued_read();
fn sd_bus_get_n_queued_write();
fn sd_bus_slot_get_floating();
fn sd_bus_slot_set_floating();
fn sd_bus_slot_set_destroy_callback();
fn sd_bus_slot_get_destroy_callback();
fn sd_bus_track_set_destroy_callback();
fn sd_bus_track_get_destroy_callback();
 }
fn main() {
let symbols = [sd_id128_get_machine_app_specific as unsafe extern "C" fn(),
sd_listen_fds_with_names as unsafe extern "C" fn(),
sd_bus_get_n_queued_read as unsafe extern "C" fn(),
sd_bus_get_n_queued_write as unsafe extern "C" fn(),
sd_bus_slot_get_floating as unsafe extern "C" fn(),
sd_bus_slot_set_floating as unsafe extern "C" fn(),
sd_bus_slot_set_destroy_callback as unsafe extern "C" fn(),
sd_bus_slot_get_destroy_callback as unsafe extern "C" fn(),
sd_bus_track_set_destroy_callback as unsafe extern "C" fn(),
sd_bus_track_get_destroy_callback as unsafe extern "C" fn(),
];
unsafe { std::ptr::read_volatile(&symbols); }
}
