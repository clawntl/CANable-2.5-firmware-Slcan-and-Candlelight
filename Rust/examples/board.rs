// SPDX-License-Identifier: AGPL-3.0-or-later
//! Prints what a board can do, from a USB product string: `cargo run --example board`.
fn main() {
    // "Candlelight 2.5 - WeAct Studio v2" is the USB product string of a WeAct v2 with this firmware
    if let Some((kind, board)) = canable25::boards::from_product("Candlelight 2.5 - WeAct Studio v2") {
        let caps = canable25::boards::caps_of(&board).unwrap();
        println!("{kind} on {board}: CAN FD {}, up to {} bit/s", caps.can_fd, caps.max_bitrate);
    }
}
