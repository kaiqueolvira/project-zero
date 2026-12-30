#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    let mut a = so_office::apps();
    a.extend(so_power::apps());
    a.extend(so_more::apps());
    so_core::main(a);
}
