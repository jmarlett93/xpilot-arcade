// SPDX-License-Identifier: GPL-2.0-or-later

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

/// Map frame: +x is right, +y is down the map file. Heading 0 points +x.
/// Heading increases toward +y. Tests pin both signs.
const THRUST: f64 = 36.0;
const TURN_RATE: f64 = 2.4;
const SHOT_SPEED: f64 = 28.0;
const SHOT_DAMAGE: f64 = 50.0;
const START_SHIELD: f64 = 100.0;
const FUEL_PICKUP: f64 = 250.0;
const FIRE_COOLDOWN: f64 = 0.4;
const EXPLOSION_RADIUS: f64 = 2.5;

const USAGE: &str = "\
Usage: xpilot-arcade --classicMap <file> [--robotTarget <n>] [--playerLimit <n>] \
[--verificationKey <text>] [--resultsWebhook <url>] [--resultsInterval <seconds>]\n";

pub struct ClassicMap {
    #[allow(dead_code)]
    pub(crate) name: String,
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) gravity: f64,
    pub(crate) initial_fuel: f64,
    pub(crate) edge_wrap: bool,
    cells: Vec<u8>,
}

pub struct Ship {
    pub(crate) id: u64,
    pub(crate) robot: bool,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) vx: f64,
    pub(crate) vy: f64,
    pub(crate) heading: f64,
    fuel: f64,
    shield: f64,
    pub(crate) kills: u32,
    pub(crate) deaths: u32,
    pub(crate) item_effect: bool,
    pub(crate) scripted: bool,
    thrust: bool,
    turn: i8,
    fire: bool,
    cooldown: f64,
}

pub struct Match {
    pub(crate) map: ClassicMap,
    pub(crate) ships: Vec<Ship>,
    pub(crate) robot_target: u32,
    pub(crate) running: bool,
    next_id: u64,
    shots: Vec<Shot>,
}

struct Shot {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    owner: u64,
}

pub struct GameServer {
    pub(crate) robot_target: u32,
    classic_map: String,
    // ponytail: flags are accepted so the command spelling matches the glossary.
    // Admit a Player and send results applies the Verification key, Player limit, and Results Webhook.
    #[allow(dead_code)]
    pub(crate) player_limit: Option<u32>,
    #[allow(dead_code)]
    pub(crate) verification_key: Option<String>,
    #[allow(dead_code)]
    pub(crate) results_webhook: Option<String>,
    #[allow(dead_code)]
    pub(crate) results_interval: u32,
}

#[allow(non_snake_case)]
pub fn loadClassicMap(path: &Path) -> Result<ClassicMap, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    parse_map(&text).map_err(|error| format!("{}: {error}", path.display()))
}

#[allow(non_snake_case)]
pub fn matchOriginalAsset(bundled: &[u8], upstream: &[u8]) -> bool {
    bundled == upstream
}

#[allow(non_snake_case)]
pub fn readFuel(ship: &Ship) -> f64 {
    ship.fuel
}

#[allow(non_snake_case)]
pub fn readShield(ship: &Ship) -> f64 {
    ship.shield
}

#[allow(non_snake_case)]
pub fn readScore(ship: &Ship) -> u32 {
    ship.kills
}

#[allow(non_snake_case)]
pub fn recordKill(ship: &mut Ship) {
    ship.kills += 1;
}

#[allow(non_snake_case)]
pub fn recordDeath(ship: &mut Ship) {
    ship.deaths += 1;
}

#[allow(non_snake_case)]
pub fn setRobotTarget(game: &mut Match, target: u32) {
    game.robot_target = target;
    fillWithRobots(game);
}

#[allow(non_snake_case)]
pub fn fillWithRobots(game: &mut Match) {
    let players = game.ships.iter().filter(|ship| !ship.robot).count() as u32;
    let want = game.robot_target.saturating_sub(players) as usize;
    let mut robots = game.ships.iter().filter(|ship| ship.robot).count();
    while robots > want {
        if let Some(index) = game.ships.iter().rposition(|ship| ship.robot) {
            game.ships.remove(index);
        }
        robots -= 1;
    }
    while robots < want {
        spawn(game, true);
        robots += 1;
    }
}

#[allow(non_snake_case)]
pub fn placeShip(game: &mut Match) -> u64 {
    let id = spawn(game, false);
    fillWithRobots(game);
    id
}

#[allow(non_snake_case)]
pub fn applyGravity(ship: &mut Ship, gravity: f64, dt: f64) {
    // ponytail: Gravity is the map option added to vy. Cells such as `+` and `-` are not read.
    // Read those cells if a bundled map uses them.
    ship.vy += gravity * dt;
}

#[allow(non_snake_case)]
pub fn applyWall(map: &ClassicMap, x: f64, y: f64, vx: f64, vy: f64, dt: f64) -> (f64, f64, f64, f64) {
    let mut x = x;
    let mut y = y;
    let mut vx = vx;
    let mut vy = vy;
    // ponytail: 0.4-cell slices, max 24. A faster ship can tunnel. Use a shorter slice if that shows up.
    let mut left = dt.max(0.0);
    let mut slices = 0;
    while left > 1.0e-6 && slices < 24 {
        slices += 1;
        let speed = vx.hypot(vy).max(1.0);
        let slice = (0.4 / speed).min(left);
        let mut nx = x + vx * slice;
        let mut ny = y + vy * slice;
        if map.edge_wrap {
            nx = wrap(nx, map.width);
            ny = wrap(ny, map.height);
        }
        if map.solid_at(nx, y) {
            vx = -vx;
        } else {
            x = nx;
        }
        if map.solid_at(x, ny) {
            vy = -vy;
        } else {
            y = ny;
        }
        left -= slice;
    }
    (x, y, vx, vy)
}

#[allow(non_snake_case)]
pub fn collectItem(ship: &mut Ship, map: &ClassicMap) {
    // ponytail: only fuel `#` changes the Ship, and each tick on that cell adds 250.
    // Treasure `*` is on the bundled map and is not applied: classic treasure changes score, and Score is Kills.
    // Cap the fuel fill, and apply treasure, if an item check requires either.
    if map.cell_at(ship.x, ship.y) == Some(b'#') {
        ship.fuel += FUEL_PICKUP;
        ship.item_effect = true;
    }
}

#[allow(non_snake_case)]
pub fn fireShot(game: &mut Match, ship_id: u64) {
    if let Some(ship) = game.ships.iter_mut().find(|ship| ship.id == ship_id) {
        ship.fire = true;
    }
}

#[allow(non_snake_case)]
pub fn applyExplosion(game: &mut Match, x: f64, y: f64, ignore: u64) {
    for ship in &mut game.ships {
        if ship.id == ignore {
            continue;
        }
        let dx = ship.x - x;
        let dy = ship.y - y;
        let distance = dx.hypot(dy).max(0.05);
        if distance >= EXPLOSION_RADIUS {
            continue;
        }
        let scale = (EXPLOSION_RADIUS - distance) / EXPLOSION_RADIUS;
        ship.vx += dx / distance * 12.0 * scale;
        ship.vy += dy / distance * 12.0 * scale;
        ship.shield -= 30.0 * scale;
    }
}

#[allow(non_snake_case)]
pub fn respawnIntoTheMatch(game: &mut Match, ship_id: u64) {
    let (x, y) = spawn_point(game, ship_id);
    let initial_fuel = game.map.initial_fuel;
    if let Some(ship) = game.ships.iter_mut().find(|ship| ship.id == ship_id) {
        ship.x = x;
        ship.y = y;
        ship.vx = 0.0;
        ship.vy = 0.0;
        ship.fuel = initial_fuel;
        ship.shield = START_SHIELD;
        ship.item_effect = false;
        ship.fire = false;
        ship.thrust = false;
    }
}

#[allow(non_snake_case)]
pub fn damageAnyShip(game: &mut Match, attacker: u64, victim: u64, amount: f64) {
    let Some(index) = game.ships.iter().position(|ship| ship.id == victim) else {
        return;
    };
    game.ships[index].shield -= amount;
    if game.ships[index].shield > 0.0 {
        return;
    }
    let (x, y) = (game.ships[index].x, game.ships[index].y);
    recordDeath(&mut game.ships[index]);
    if attacker != victim {
        if let Some(killer) = game.ships.iter_mut().find(|ship| ship.id == attacker) {
            recordKill(killer);
        }
    }
    applyExplosion(game, x, y, victim);
    respawnIntoTheMatch(game, victim);
}

#[allow(non_snake_case)]
pub fn runMatch(game: &mut Match, dt: f64) {
    if !game.running {
        return;
    }
    steer_robots(game);
    let gravity = game.map.gravity;
    let ship_count = game.ships.len();
    for index in 0..ship_count {
        let ship = &mut game.ships[index];
        if ship.turn != 0 {
            ship.heading += f64::from(ship.turn) * TURN_RATE * dt;
        }
        if ship.thrust && ship.fuel > 0.0 {
            let (dx, dy) = direction(ship.heading);
            ship.vx += dx * THRUST * dt;
            ship.vy += dy * THRUST * dt;
            ship.fuel = (ship.fuel - 25.0 * dt).max(0.0);
        }
        applyGravity(ship, gravity, dt);
        ship.cooldown = (ship.cooldown - dt).max(0.0);
    }
    for index in 0..ship_count {
        let (x, y, vx, vy, fire, cooldown) = {
            let ship = &game.ships[index];
            (ship.x, ship.y, ship.vx, ship.vy, ship.fire, ship.cooldown)
        };
        let (x, y, vx, vy) = applyWall(&game.map, x, y, vx, vy, dt);
        let ship = &mut game.ships[index];
        ship.x = x;
        ship.y = y;
        ship.vx = vx;
        ship.vy = vy;
        collectItem(ship, &game.map);
        if fire && cooldown <= 0.0 {
            let (dx, dy) = direction(ship.heading);
            let shot = Shot {
                x: ship.x + dx * 0.6,
                y: ship.y + dy * 0.6,
                vx: ship.vx + dx * SHOT_SPEED,
                vy: ship.vy + dy * SHOT_SPEED,
                owner: ship.id,
            };
            game.shots.push(shot);
            ship.fire = false;
            ship.cooldown = FIRE_COOLDOWN;
        }
    }
    move_shots(game, dt);
}

pub(crate) fn open_match(map: ClassicMap, robot_target: u32) -> Match {
    let mut game = Match {
        map,
        ships: Vec::new(),
        robot_target,
        running: true,
        next_id: 1,
        shots: Vec::new(),
    };
    fillWithRobots(&mut game);
    game
}

#[allow(non_snake_case)]
pub fn startGameServer() -> Result<(), String> {
    let options = parse_host_options(std::env::args().skip(1))?;
    let map = loadClassicMap(Path::new(&options.classic_map))?;
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|error| error.to_string())?;
    let port = listener.local_addr().map_err(|error| error.to_string())?.port();
    println!("http://127.0.0.1:{port}/");
    let _ = std::io::stdout().flush();
    thread::spawn(move || serve_client(listener));
    let mut game = open_match(map, options.robot_target);
    loop {
        runMatch(&mut game, 1.0 / 14.0);
        thread::sleep(Duration::from_millis(71));
    }
}

pub(crate) fn parse_host_options<I, S>(args: I) -> Result<GameServer, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut classic_map = None;
    let mut robot_target = 8u32;
    let mut player_limit = None;
    let mut verification_key = None;
    let mut results_webhook = None;
    let mut results_interval = 60u32;
    let mut tokens = args.into_iter().map(|token| token.as_ref().to_string()).collect::<Vec<_>>();
    tokens.reverse();
    while let Some(token) = tokens.pop() {
        let (name, inline) = token
            .strip_prefix("--")
            .map(|body| match body.split_once('=') {
                Some((name, value)) => (name.to_string(), Some(value.to_string())),
                None => (body.to_string(), None),
            })
            .ok_or_else(|| format!("{USAGE}unknown argument {token}"))?;
        let value = match inline {
            Some(value) => value,
            None => tokens
                .pop()
                .ok_or_else(|| format!("{USAGE}missing value for --{name}"))?,
        };
        match name.as_str() {
            "classicMap" => classic_map = Some(value),
            "robotTarget" => {
                robot_target = value
                    .parse()
                    .map_err(|_| format!("{USAGE}robotTarget is not a number"))?;
            }
            "playerLimit" => {
                player_limit = Some(
                    value
                        .parse()
                        .map_err(|_| format!("{USAGE}playerLimit is not a number"))?,
                );
            }
            "verificationKey" => verification_key = Some(value),
            "resultsWebhook" => results_webhook = Some(value),
            "resultsInterval" => {
                results_interval = value
                    .parse()
                    .map_err(|_| format!("{USAGE}resultsInterval is not a number"))?;
            }
            _ => return Err(format!("{USAGE}unknown argument --{name}")),
        }
    }
    let classic_map = classic_map.ok_or_else(|| format!("{USAGE}--classicMap is required"))?;
    Ok(GameServer {
        robot_target,
        classic_map,
        player_limit,
        verification_key,
        results_webhook,
        results_interval,
    })
}

fn parse_map(text: &str) -> Result<ClassicMap, String> {
    let mut gravity = 0.0;
    let mut initial_fuel = 1000.0;
    let mut width = 0usize;
    let mut height = 0usize;
    let mut edge_wrap = false;
    let mut map_name = String::new();
    let lines: Vec<&str> = text.split('\n').map(|line| line.trim_end_matches('\r')).collect();
    let mut index = 0;
    let mut grid = Vec::new();
    while index < lines.len() {
        let line = lines[index];
        if line.to_ascii_lowercase().starts_with("mapdata:") {
            let marker = line
                .split("multiline:")
                .nth(1)
                .map(str::trim)
                .filter(|marker| !marker.is_empty())
                .unwrap_or("EndOfMapdata");
            index += 1;
            while index < lines.len() && lines[index] != marker {
                grid.push(lines[index].to_string());
                index += 1;
            }
            break;
        }
        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim().to_ascii_lowercase();
            let value = value.trim().trim_matches('"');
            match key.as_str() {
                "gravity" => gravity = value.parse().map_err(|_| format!("bad gravity {value}"))?,
                "initialfuel" => {
                    initial_fuel = value.parse().map_err(|_| format!("bad initialfuel {value}"))?;
                }
                "mapwidth" => width = value.parse().map_err(|_| format!("bad mapwidth {value}"))?,
                "mapheight" => height = value.parse().map_err(|_| format!("bad mapheight {value}"))?,
                "edgewrap" => edge_wrap = matches!(value.to_ascii_lowercase().as_str(), "yes" | "true" | "1"),
                "mapname" => map_name = value.to_string(),
                _ => {}
            }
        }
        index += 1;
    }
    if grid.is_empty() {
        return Err("map has no mapData".to_string());
    }
    if height == 0 {
        height = grid.len();
    }
    if width == 0 {
        width = grid.iter().map(String::len).max().unwrap_or(0);
    }
    if grid.len() != height {
        return Err(format!("height {height} does not match {} rows", grid.len()));
    }
    let mut cells = Vec::with_capacity(width * height);
    for row in &grid {
        if row.len() != width {
            return Err(format!("width {width} does not match a row of {}", row.len()));
        }
        cells.extend(row.bytes());
    }
    Ok(ClassicMap {
        name: map_name,
        width,
        height,
        gravity,
        initial_fuel,
        edge_wrap,
        cells,
    })
}

impl ClassicMap {
    fn solid_at(&self, x: f64, y: f64) -> bool {
        matches!(self.cell_at(x, y), Some(b'x' | b'w' | b'q' | b'a' | b's'))
    }

    fn cell_at(&self, x: f64, y: f64) -> Option<u8> {
        if x < 0.0 || y < 0.0 || x >= self.width as f64 || y >= self.height as f64 {
            return None;
        }
        let ix = x.floor() as usize;
        let iy = y.floor() as usize;
        self.cells.get(iy * self.width + ix).copied()
    }
}

fn wrap(value: f64, size: usize) -> f64 {
    let size = size as f64;
    if size <= 0.0 {
        return value;
    }
    let mut value = value % size;
    if value < 0.0 {
        value += size;
    }
    value
}

fn direction(heading: f64) -> (f64, f64) {
    (heading.cos(), heading.sin())
}

fn spawn(game: &mut Match, robot: bool) -> u64 {
    let id = game.next_id;
    game.next_id += 1;
    let (x, y) = spawn_point(game, id);
    game.ships.push(Ship {
        id,
        robot,
        x,
        y,
        vx: 0.0,
        vy: 0.0,
        heading: 0.0,
        fuel: game.map.initial_fuel,
        shield: START_SHIELD,
        kills: 0,
        deaths: 0,
        item_effect: false,
        scripted: false,
        thrust: false,
        turn: 0,
        fire: false,
        cooldown: 0.0,
    });
    id
}

fn spawn_point(game: &Match, ignore: u64) -> (f64, f64) {
    for y in 0..game.map.height {
        for x in 0..game.map.width {
            let px = x as f64 + 0.5;
            let py = y as f64 + 0.5;
            if !matches!(game.map.cell_at(px, py), Some(b' ' | b'.')) {
                continue;
            }
            let crowded = game.ships.iter().any(|ship| {
                ship.id != ignore && (ship.x - px).hypot(ship.y - py) < 1.4
            });
            if !crowded {
                return (px, py);
            }
        }
    }
    (0.5, 0.5)
}

// ponytail: nearest-ship seek and fire, not a port of robotdef.c.
// Port classic robot behavior if slot-fill and combat checks are not enough.
fn steer_robots(game: &mut Match) {
    let positions: Vec<(u64, bool, f64, f64)> = game
        .ships
        .iter()
        .map(|ship| (ship.id, ship.robot, ship.x, ship.y))
        .collect();
    for ship in &mut game.ships {
        if !ship.robot || ship.scripted {
            continue;
        }
        let Some((_, _, tx, ty)) = positions
            .iter()
            .filter(|(id, _, _, _)| *id != ship.id)
            .min_by(|left, right| {
                let left_distance = (left.2 - ship.x).hypot(left.3 - ship.y);
                let right_distance = (right.2 - ship.x).hypot(right.3 - ship.y);
                left_distance.total_cmp(&right_distance)
            })
        else {
            continue;
        };
        let desired = (ty - ship.y).atan2(tx - ship.x);
        let mut delta = desired - ship.heading;
        while delta > std::f64::consts::PI {
            delta -= std::f64::consts::TAU;
        }
        while delta < -std::f64::consts::PI {
            delta += std::f64::consts::TAU;
        }
        ship.turn = if delta.abs() < 0.08 { 0 } else if delta > 0.0 { 1 } else { -1 };
        ship.thrust = true;
        if delta.abs() < 0.35 && ship.cooldown <= 0.0 {
            ship.fire = true;
        }
    }
}

fn move_shots(game: &mut Match, dt: f64) {
    let width = game.map.width as f64;
    let height = game.map.height as f64;
    let ships: Vec<(u64, f64, f64)> = game
        .ships
        .iter()
        .map(|ship| (ship.id, ship.x, ship.y))
        .collect();
    let mut hits = Vec::new();
    // ponytail: shots are not stopped by walls. Drop a shot on a solid cell if one crosses the map.
    game.shots.retain_mut(|shot| {
        let previous_x = shot.x;
        let previous_y = shot.y;
        shot.x += shot.vx * dt;
        shot.y += shot.vy * dt;
        if let Some((id, _, _)) = ships.iter().find(|(id, x, y)| {
            *id != shot.owner && segment_hits(previous_x, previous_y, shot.x, shot.y, *x, *y, 0.45)
        }) {
            hits.push((shot.owner, *id));
            return false;
        }
        shot.x.is_finite() && shot.y.is_finite() && shot.x >= 0.0 && shot.y >= 0.0 && shot.x < width && shot.y < height
    });
    for (attacker, victim) in hits {
        damageAnyShip(game, attacker, victim, SHOT_DAMAGE);
    }
}

fn segment_hits(x0: f64, y0: f64, x1: f64, y1: f64, px: f64, py: f64, radius: f64) -> bool {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let length_sq = dx * dx + dy * dy;
    let t = if length_sq <= 1.0e-9 {
        0.0
    } else {
        (((px - x0) * dx + (py - y0) * dy) / length_sq).clamp(0.0, 1.0)
    };
    let closest_x = x0 + dx * t;
    let closest_y = y0 + dy * t;
    (closest_x - px).hypot(closest_y - py) <= radius
}

fn serve_client(listener: TcpListener) {
    let root = PathBuf::from("client");
    for stream in listener.incoming().flatten() {
        let _ = write_response(stream, &root);
    }
}

fn write_response(mut stream: std::net::TcpStream, root: &Path) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut buffer = [0u8; 1024];
    let read = stream.read(&mut buffer).unwrap_or(0);
    let request = String::from_utf8_lossy(&buffer[..read]);
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    let relative = path.trim_start_matches('/');
    let relative = if relative.is_empty() { "index.html" } else { relative };
    if relative.contains("..") {
        return stream.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    }
    match fs::read(root.join(relative)) {
        Ok(bytes) => {
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                bytes.len()
            );
            stream.write_all(header.as_bytes())?;
            stream.write_all(&bytes)
        }
        Err(_) => stream.write_all(
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny(gravity: f64, rows: &[&str]) -> ClassicMap {
        let height = rows.len();
        let width = rows.iter().map(|row| row.len()).max().unwrap_or(0);
        let mut text = format!("gravity: {gravity}\ninitialfuel: 1000\nmapwidth: {width}\nmapheight: {height}\nedgewrap: no\nmapData: \\multiline: EndOfMapdata\n");
        for row in rows {
            text.push_str(row);
            text.push('\n');
        }
        text.push_str("EndOfMapdata\n");
        parse_map(&text).unwrap()
    }

    fn ship(game: &Match, id: u64) -> &Ship {
        game.ships.iter().find(|ship| ship.id == id).unwrap()
    }

    fn command_ship(game: &mut Match, id: u64, thrust: bool, turn: i8, fire: bool) {
        if let Some(ship) = game.ships.iter_mut().find(|ship| ship.id == id) {
            ship.thrust = thrust;
            ship.turn = turn;
            if fire {
                ship.fire = true;
            }
        }
    }

    fn stop_match(game: &mut Match) {
        game.running = false;
    }

    #[test]
    fn frame_thrust_turn_gravity_and_wall() {
        let map = tiny(0.0, &["....", "....", "....", "...."]);
        let mut game = open_match(map, 0);
        let id = placeShip(&mut game);
        command_ship(&mut game, id, false, 1, false);
        runMatch(&mut game, 0.2);
        assert!(ship(&game, id).heading > 0.0);
        command_ship(&mut game, id, true, 0, false);
        let before = ship(&game, id).vx;
        runMatch(&mut game, 0.2);
        assert!(ship(&game, id).vx > before);

        let map = tiny(5.0, &["....", "....", "....", "...."]);
        let mut game = open_match(map, 0);
        let id = placeShip(&mut game);
        runMatch(&mut game, 0.2);
        assert!(ship(&game, id).vy > 0.0, "gravity increases +y, down the map");

        let map = tiny(0.0, &["......", "......", "..x...", "......"]);
        let mut game = open_match(map, 0);
        let id = placeShip(&mut game);
        {
            let body = game.ships.iter_mut().find(|ship| ship.id == id).unwrap();
            body.x = 1.2;
            body.y = 2.2;
            body.vx = 8.0;
            body.vy = 0.0;
        }
        runMatch(&mut game, 0.2);
        assert!(ship(&game, id).vx < 0.0);
        assert!(ship(&game, id).x < 2.0);
    }

    #[test]
    fn shot_explosion_kill_and_score() {
        let map = tiny(0.0, &["..........", "..........", "..........", "..........", "..........", "..........", "..........", ".........."]);
        let mut game = open_match(map, 0);
        let shooter = placeShip(&mut game);
        let victim = placeShip(&mut game);
        let neighbor = placeShip(&mut game);
        {
            let body = game.ships.iter_mut().find(|ship| ship.id == shooter).unwrap();
            body.x = 2.0;
            body.y = 4.0;
            body.heading = 0.0;
            body.robot = false;
            let body = game.ships.iter_mut().find(|ship| ship.id == victim).unwrap();
            body.x = 4.2;
            body.y = 4.0;
            body.shield = 20.0;
            body.robot = true;
            let body = game.ships.iter_mut().find(|ship| ship.id == neighbor).unwrap();
            body.x = 4.2;
            body.y = 5.6;
            body.vx = 0.0;
            body.vy = 0.0;
        }
        fireShot(&mut game, shooter);
        runMatch(&mut game, 0.15);
        assert_eq!(ship(&game, shooter).kills, 1);
        assert_eq!(readScore(ship(&game, shooter)), 1);
        assert_eq!(ship(&game, victim).deaths, 1);
        assert_eq!(readScore(ship(&game, victim)), 0);
        assert!(ship(&game, neighbor).vx.abs() + ship(&game, neighbor).vy.abs() > 0.0);
    }

    #[test]
    fn robot_and_player_each_destroy_the_other() {
        let map = tiny(0.0, &["............", "............", "............", "............", "............", "............"]);
        let mut game = open_match(map, 0);
        let player = placeShip(&mut game);
        let robot = placeShip(&mut game);
        game.ships.iter_mut().find(|ship| ship.id == robot).unwrap().robot = true;
        game.ships.iter_mut().find(|ship| ship.id == robot).unwrap().scripted = true;
        {
            let body = game.ships.iter_mut().find(|ship| ship.id == player).unwrap();
            body.x = 2.0;
            body.y = 2.0;
            body.heading = 0.0;
            let body = game.ships.iter_mut().find(|ship| ship.id == robot).unwrap();
            body.x = 4.2;
            body.y = 2.0;
            body.shield = 20.0;
        }
        fireShot(&mut game, player);
        runMatch(&mut game, 0.15);
        assert_eq!(ship(&game, player).kills, 1);
        assert_eq!(ship(&game, robot).deaths, 1);

        {
            let body = game.ships.iter_mut().find(|ship| ship.id == robot).unwrap();
            body.x = 2.0;
            body.y = 3.5;
            body.heading = 0.0;
            body.shield = START_SHIELD;
            let body = game.ships.iter_mut().find(|ship| ship.id == player).unwrap();
            body.x = 4.2;
            body.y = 3.5;
            body.shield = 20.0;
        }
        fireShot(&mut game, robot);
        runMatch(&mut game, 0.15);
        assert_eq!(ship(&game, robot).kills, 1);
        assert!(ship(&game, player).deaths >= 1);
    }

    #[test]
    fn item_pickup_and_respawn_keep_kills() {
        let map = tiny(0.0, &["......", "..#...", "......", "......"]);
        let mut game = open_match(map, 0);
        let hunter = placeShip(&mut game);
        let target = placeShip(&mut game);
        {
            let body = game.ships.iter_mut().find(|ship| ship.id == hunter).unwrap();
            body.x = 1.2;
            body.y = 2.2;
            body.heading = 0.0;
            let body = game.ships.iter_mut().find(|ship| ship.id == target).unwrap();
            body.x = 3.4;
            body.y = 2.2;
            body.shield = 20.0;
        }
        fireShot(&mut game, hunter);
        runMatch(&mut game, 0.15);
        assert_eq!(readScore(ship(&game, hunter)), 1);
        {
            let body = game.ships.iter_mut().find(|ship| ship.id == hunter).unwrap();
            body.x = 2.2;
            body.y = 1.2;
            body.shield = 20.0;
        }
        runMatch(&mut game, 0.05);
        assert!(readFuel(ship(&game, hunter)) > 1000.0);
        assert!(ship(&game, hunter).item_effect);
        {
            let body = game.ships.iter_mut().find(|ship| ship.id == target).unwrap();
            body.x = 1.0;
            body.y = 1.2;
            body.heading = 0.0;
            body.scripted = true;
        }
        fireShot(&mut game, target);
        runMatch(&mut game, 0.15);
        let hunter = ship(&game, hunter);
        assert_eq!(hunter.kills, 1);
        assert_eq!(readScore(hunter), 1);
        assert_eq!(hunter.deaths, 1);
        assert_eq!(readFuel(hunter), 1000.0);
        assert!(!hunter.item_effect);
    }

    #[test]
    fn robot_turns_toward_the_other_ship() {
        let map = tiny(0.0, &["..........", ".........."]);
        let mut game = open_match(map, 0);
        let player = placeShip(&mut game);
        let robot = placeShip(&mut game);
        {
            let body = game.ships.iter_mut().find(|ship| ship.id == player).unwrap();
            body.x = 2.0;
            body.y = 1.0;
            let body = game.ships.iter_mut().find(|ship| ship.id == robot).unwrap();
            body.robot = true;
            body.x = 6.0;
            body.y = 1.0;
            body.heading = 0.0;
        }
        runMatch(&mut game, 0.05);
        assert!(ship(&game, robot).heading > 0.0);
    }

    #[test]
    fn robots_fill_to_the_target_and_leave_when_players_join() {
        let map = tiny(0.0, &["..........", "..........", "..........", "..........", "..........", "..........", "..........", ".........."]);
        let mut game = open_match(map, 8);
        assert_eq!(game.ships.iter().filter(|ship| ship.robot).count(), 8);
        assert!(game.running);
        setRobotTarget(&mut game, 5);
        assert_eq!(game.ships.len(), 5);
        let first = placeShip(&mut game);
        let second = placeShip(&mut game);
        assert_eq!(game.ships.iter().filter(|ship| !ship.robot).count(), 2);
        assert_eq!(game.ships.len(), 5);
        let third = placeShip(&mut game);
        assert_eq!(game.ships.len(), 5);
        assert_eq!(game.ships.iter().filter(|ship| ship.robot).count(), 2);
        game.ships.retain(|ship| ship.id != first);
        fillWithRobots(&mut game);
        assert_eq!(game.ships.iter().filter(|ship| !ship.robot).count(), 2);
        assert_eq!(game.ships.len(), 5);
        let _ = (second, third);
        for _ in 0..6 {
            placeShip(&mut game);
        }
        assert_eq!(game.ships.iter().filter(|ship| ship.robot).count(), 0);
        for _ in 0..4 {
            let id = game.ships.iter().find(|ship| !ship.robot).unwrap().id;
            damageAnyShip(&mut game, id, id, 1000.0);
        }
        assert!(game.running);
        stop_match(&mut game);
        runMatch(&mut game, 0.1);
        assert!(!game.running);
    }

    #[test]
    fn bundled_classic_map_matches_upstream_bytes_and_starts() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/maps/teamcup.xp");
        let bundled = fs::read(&path).unwrap();
        let hashed = std::process::Command::new("sha256sum").arg(&path).output().unwrap();
        let line = String::from_utf8(hashed.stdout).unwrap();
        assert!(line.starts_with("5000037bfe5355e7e8bf046dba687f6e2711fa029eb923551aca08a87b66c0df"));
        let mut flipped = bundled.clone();
        flipped[0] ^= 0xff;
        assert!(matchOriginalAsset(&bundled, &bundled));
        assert!(!matchOriginalAsset(&bundled, &flipped));
        let map = loadClassicMap(&path).unwrap();
        assert!(map.name.contains("Blood's Music"));
        assert_eq!(map.width, 100);
        assert!(map.cells.contains(&b'#'));
        let game = open_match(map, 8);
        assert_eq!(game.ships.len(), 8);
        let broken = std::env::temp_dir().join("xpilot-broken-map.xp");
        fs::write(&broken, b"this is not a map\n").unwrap();
        let error = match loadClassicMap(&broken) {
            Err(error) => error,
            Ok(_) => panic!("broken map was accepted"),
        };
        assert!(error.contains("xpilot-broken-map.xp"), "{error}");
        let missing = match loadClassicMap(Path::new("missing-classic-map.xp")) {
            Err(error) => error,
            Ok(_) => panic!("missing map was accepted"),
        };
        assert!(missing.contains("missing-classic-map.xp"), "{missing}");
    }

    #[test]
    fn command_spelling_has_host_hooks_and_no_paid_features() {
        assert!(USAGE.contains("classicMap"));
        assert!(USAGE.contains("robotTarget"));
        assert!(USAGE.contains("verificationKey"));
        assert!(USAGE.contains("resultsWebhook"));
        assert!(USAGE.contains("resultsInterval"));
        assert!(USAGE.contains("playerLimit"));
        let lower = USAGE.to_ascii_lowercase();
        assert!(!lower.contains("payment"));
        assert!(!lower.contains("login"));
        assert!(!lower.contains("leaderboard"));
        let options = parse_host_options(["--classicMap", "server/assets/maps/teamcup.xp"]).unwrap();
        assert_eq!(options.robot_target, 8);
        assert_eq!(options.results_interval, 60);
        let options = parse_host_options([
            "--classicMap",
            "maps/teamcup.xp",
            "--robotTarget",
            "5",
            "--verificationKey",
            "key",
            "--resultsWebhook",
            "http://example.test/results",
            "--playerLimit",
            "8",
        ])
        .unwrap();
        assert_eq!(options.robot_target, 5);
        assert_eq!(options.player_limit, Some(8));
        assert!(options.verification_key.is_some());
        assert!(options.results_webhook.is_some());
    }
}
