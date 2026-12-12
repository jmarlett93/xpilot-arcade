// SPDX-License-Identifier: GPL-2.0-or-later

fn main() {
    if let Err(error) = xpilot_arcade::startGameServer() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
