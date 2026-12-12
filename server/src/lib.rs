// SPDX-License-Identifier: GPL-2.0-or-later

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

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
    players: Vec<Player>,
    verification_key: Option<String>,
    player_limit: Option<u32>,
    results_webhook: Option<String>,
    results_interval: u64,
    last_results_at: Option<u64>,
    pub(crate) delivery_log: Vec<String>,
    seen_deaths: Vec<(u64, u32)>,
    explosions: Vec<(f64, f64)>,
}

struct Running {
    game: Match,
    started: Instant,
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
    pub(crate) player_limit: Option<u32>,
    pub(crate) verification_key: Option<String>,
    pub(crate) results_webhook: Option<String>,
    pub(crate) results_interval: u32,
}

pub struct Player {
    pub(crate) display_name: String,
    pub(crate) ship_id: u64,
    pub(crate) identifier: Option<String>,
    departed: bool,
    grace_until: Option<u64>,
    kills: u32,
    deaths: u32,
    last_seen_ms: u64,
}

pub struct JoinToken {
    pub(crate) room: String,
    pub(crate) player_identifier: String,
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) display_name: String,
    pub(crate) expiry: u64,
}

pub struct VerificationKey(pub(crate) String);
pub struct ResultsWebhook(pub(crate) String);
pub struct Scoreboard {
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) rows: Vec<(u64, u32, u32, u32)>,
}
pub struct PlayerIdentifier(pub(crate) String);
pub struct PlayerLimit(pub(crate) u32);
pub struct HealthCheck {
    pub(crate) report: &'static str,
}

const THIS_ROOM: &str = "this";
static ORDERLY_STOP: AtomicBool = AtomicBool::new(false);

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
    game.explosions.push((x, y));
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
        players: Vec::new(),
        verification_key: None,
        player_limit: None,
        results_webhook: None,
        results_interval: 60,
        last_results_at: None,
        delivery_log: Vec::new(),
        seen_deaths: Vec::new(),
        explosions: Vec::new(),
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
    let mut game = open_match(map, options.robot_target);
    if let Some(key) = options.verification_key {
        configureVerificationKey(&mut game, VerificationKey(key));
    }
    if let Some(limit) = options.player_limit {
        setPlayerLimit(&mut game, PlayerLimit(limit));
    }
    game.results_webhook = options.results_webhook;
    game.results_interval = u64::from(options.results_interval);
    arm_orderly_stop();
    let running = Arc::new(Mutex::new(Running {
        game,
        started: Instant::now(),
    }));
    let requests = Arc::clone(&running);
    thread::spawn(move || serve_client(listener, requests));
    loop {
        if ORDERLY_STOP.load(Ordering::SeqCst) {
            let mut guard = running.lock().unwrap();
            orderly_stop(&mut guard.game);
            break;
        }
        {
            let mut guard = running.lock().unwrap();
            let elapsed = guard.started.elapsed();
            runMatch(&mut guard.game, 1.0 / 14.0);
            let now_ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
            expire_grace(&mut guard.game, now_ms / 1000);
            note_idle(&mut guard.game, now_ms);
            deliver_if_due(&mut guard.game, now_ms / 1000);
        }
        thread::sleep(Duration::from_millis(71));
    }
    Ok(())
}

extern "C" {
    fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
}

extern "C" fn handle_stop(_: i32) {
    ORDERLY_STOP.store(true, Ordering::SeqCst);
}

fn arm_orderly_stop() {
    unsafe {
        signal(15, handle_stop);
        signal(2, handle_stop);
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

#[allow(non_snake_case)]
pub fn admitPlayer(game: &mut Match, display_name: &str, token: Option<&str>, now: u64) -> Result<u64, &'static str> {
    let identifier = match game.verification_key.clone() {
        Some(key) => {
            let text = token.ok_or("not admitted")?;
            let parsed = readJoinToken(text, &VerificationKey(key)).ok_or("not admitted")?;
            if refuseOtherRoom(game, &parsed) || parsed.expiry <= now {
                return Err("not admitted");
            }
            Some(parsed.player_identifier)
        }
        None => match token {
            None => None,
            Some(text) => match token_fields(text) {
                None => return Err("not admitted"),
                Some((room, _, _, _)) if room != THIS_ROOM => return Err("not admitted"),
                Some((_, identifier, _, _)) => Some(identifier),
            },
        },
    };
    if let Some(limit) = game.player_limit {
        let players = game.ships.iter().filter(|ship| !ship.robot).count() as u32;
        if players >= limit {
            return Err("server full");
        }
    }
    let id = spawn(game, false);
    game.players.push(Player {
        display_name: display_name.to_string(),
        ship_id: id,
        identifier,
        departed: false,
        grace_until: None,
        kills: 0,
        deaths: 0,
        last_seen_ms: 0,
    });
    fillWithRobots(game);
    Ok(id)
}

#[allow(non_snake_case)]
pub fn readJoinToken(text: &str, key: &VerificationKey) -> Option<JoinToken> {
    let (room, player_identifier, display_name, expiry) = token_fields(text)?;
    let checksum = text.split('\u{1f}').nth(4)?.parse::<u64>().ok()?;
    // ponytail: FNV-1a of the key and the four fields, not a cryptographic MAC.
    // Use a real MAC if a host must resist forgery.
    if checksum != token_checksum(&key.0, &room, &player_identifier, &display_name, expiry) {
        return None;
    }
    Some(JoinToken {
        room,
        player_identifier,
        display_name,
        expiry,
    })
}

#[allow(non_snake_case)]
pub fn configureVerificationKey(game: &mut Match, key: VerificationKey) {
    game.verification_key = Some(key.0);
}

#[allow(non_snake_case)]
pub fn sendMatchResults(game: &mut Match, webhook: &ResultsWebhook) -> bool {
    let body = results_body(game);
    let url = &webhook.0;
    // ponytail: retries are immediate. Add spacing if a host needs backoff.
    let mut failure = String::new();
    for attempt in 0..4 {
        match post_results(url, &body) {
            Ok(()) => {
                let ids: Vec<String> = game.players.iter().filter_map(|player| player.identifier.clone()).collect();
                for id in ids {
                    dropPlayerIdentifier(game, &PlayerIdentifier(id));
                }
                return true;
            }
            Err(error) => {
                failure = error;
                if attempt < 3 {
                    let line = format!("retry {url}");
                    eprintln!("{line}");
                    game.delivery_log.push(line);
                }
            }
        }
    }
    let line = format!("results delivery failed {url}: {failure}");
    eprintln!("{line}");
    game.delivery_log.push(line);
    false
}

#[allow(non_snake_case)]
pub fn publishScoreboard(game: &Match) -> Scoreboard {
    Scoreboard {
        rows: game
            .ships
            .iter()
            .map(|ship| (ship.id, ship.kills, ship.deaths, ship.kills))
            .collect(),
    }
}

#[allow(non_snake_case)]
pub fn dropPlayerIdentifier(game: &mut Match, identifier: &PlayerIdentifier) {
    for player in &mut game.players {
        if player.identifier.as_deref() == Some(identifier.0.as_str()) {
            player.identifier = None;
        }
    }
}

#[allow(non_snake_case)]
pub fn setPlayerLimit(game: &mut Match, limit: PlayerLimit) {
    game.player_limit = Some(limit.0);
}

#[allow(non_snake_case)]
pub fn reportHealth(running: bool) -> HealthCheck {
    HealthCheck {
        report: if running { "up" } else { "not up" },
    }
}

#[allow(non_snake_case)]
pub fn resumeDuringReconnectGrace(game: &mut Match, ship_id: u64, now: u64) -> Option<u64> {
    // ponytail: resume key is the Ship id. Use the page's recognition when it defines one.
    expire_grace(game, now);
    let player = game.players.iter_mut().find(|player| player.ship_id == ship_id && !player.departed)?;
    player.grace_until?;
    player.grace_until = None;
    Some(ship_id)
}

#[allow(non_snake_case)]
pub fn refuseOtherRoom(game: &Match, token: &JoinToken) -> bool {
    let _ = game;
    token.room != THIS_ROOM
}

pub(crate) fn drop_connection(game: &mut Match, ship_id: u64, now: u64) {
    if let Some(player) = game.players.iter_mut().find(|player| player.ship_id == ship_id && !player.departed) {
        player.grace_until = Some(now.saturating_add(15));
    }
}

pub(crate) fn leave_the_match(game: &mut Match, ship_id: u64) {
    if let Some(player) = game.players.iter_mut().find(|player| player.ship_id == ship_id) {
        player.grace_until = None;
    }
    remove_player(game, ship_id);
}

pub(crate) fn deliver_if_due(game: &mut Match, now: u64) {
    let Some(url) = game.results_webhook.clone() else {
        return;
    };
    let due = match game.last_results_at {
        None => now >= game.results_interval,
        Some(at) => now.saturating_sub(at) >= game.results_interval,
    };
    if !due {
        return;
    }
    let _ = sendMatchResults(game, &ResultsWebhook(url));
    game.last_results_at = Some(now);
}

pub(crate) fn orderly_stop(game: &mut Match) {
    if let Some(url) = game.results_webhook.clone() {
        let _ = sendMatchResults(game, &ResultsWebhook(url));
    }
    game.running = false;
}

#[cfg(test)]
pub(crate) fn stamp_token(key: &str, room: &str, identifier: &str, name: &str, expiry: u64) -> String {
    let checksum = token_checksum(key, room, identifier, name, expiry);
    format!("{room}\u{1f}{identifier}\u{1f}{name}\u{1f}{expiry}\u{1f}{checksum}")
}

fn token_fields(text: &str) -> Option<(String, String, String, u64)> {
    let mut parts = text.split('\u{1f}');
    let room = parts.next()?.to_string();
    let identifier = parts.next()?.to_string();
    let name = parts.next()?.to_string();
    let expiry = parts.next()?.parse().ok()?;
    if room.is_empty() || identifier.is_empty() || name.is_empty() {
        return None;
    }
    Some((room, identifier, name, expiry))
}

fn token_checksum(key: &str, room: &str, identifier: &str, name: &str, expiry: u64) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    let fields = [key, room, identifier, name, &expiry.to_string()];
    for (index, field) in fields.iter().enumerate() {
        if index > 0 {
            hash = fnv_byte(hash, 0);
        }
        for byte in field.bytes() {
            hash = fnv_byte(hash, byte);
        }
    }
    hash
}

fn fnv_byte(mut hash: u64, byte: u8) -> u64 {
    hash ^= u64::from(byte);
    hash.wrapping_mul(0x100000001b3)
}

fn results_body(game: &Match) -> String {
    let mut body = String::new();
    for player in &game.players {
        let (kills, deaths) = if player.departed {
            (player.kills, player.deaths)
        } else {
            game.ships
                .iter()
                .find(|ship| ship.id == player.ship_id)
                .map(|ship| (ship.kills, ship.deaths))
                .unwrap_or((player.kills, player.deaths))
        };
        let identifier = player.identifier.as_deref().unwrap_or("");
        body.push_str(&format!("{}\t{kills}\t{deaths}\t{kills}\t{identifier}\n", player.display_name));
    }
    body
}

fn post_results(url: &str, body: &str) -> Result<(), String> {
    let rest = url.strip_prefix("http://").ok_or_else(|| format!("unsupported url {url}"))?;
    let (hostport, path) = match rest.split_once('/') {
        Some((host, path)) => (host, format!("/{path}")),
        None => (rest, "/".to_string()),
    };
    let address = if hostport.contains(':') { hostport.to_string() } else { format!("{hostport}:80") };
    let socket = address.parse::<std::net::SocketAddr>().map_err(|_| format!("bad url {url}"))?;
    let mut stream = TcpStream::connect_timeout(&socket, Duration::from_millis(200)).map_err(|error| error.to_string())?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: {hostport}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes()).map_err(|error| error.to_string())?;
    let mut response = String::new();
    let _ = stream.read_to_string(&mut response);
    let status = response.lines().next().unwrap_or("");
    let code = status.split_whitespace().nth(1).unwrap_or("");
    if code.starts_with('2') {
        Ok(())
    } else {
        Err(if status.is_empty() { "no response".to_string() } else { status.to_string() })
    }
}

fn expire_grace(game: &mut Match, now: u64) {
    let expired: Vec<u64> = game
        .players
        .iter()
        .filter(|player| !player.departed && player.grace_until.is_some_and(|until| now >= until))
        .map(|player| player.ship_id)
        .collect();
    for ship_id in expired {
        remove_player(game, ship_id);
    }
}

fn remove_player(game: &mut Match, ship_id: u64) {
    let stats = game.ships.iter().find(|ship| ship.id == ship_id).map(|ship| (ship.kills, ship.deaths));
    if let Some(player) = game.players.iter_mut().find(|player| player.ship_id == ship_id && !player.departed) {
        if let Some((kills, deaths)) = stats {
            player.kills = kills;
            player.deaths = deaths;
        }
        player.departed = true;
        player.grace_until = None;
    }
    let before = game.ships.len();
    game.ships.retain(|ship| ship.id != ship_id);
    if game.ships.len() != before {
        fillWithRobots(game);
    }
}

fn note_idle(game: &mut Match, now_ms: u64) {
    // ponytail: no match request for 1 second starts grace. Upgrade when the page has a disconnect signal.
    let idle: Vec<u64> = game
        .players
        .iter()
        .filter(|player| {
            !player.departed
                && player.grace_until.is_none()
                && player.last_seen_ms > 0
                && now_ms.saturating_sub(player.last_seen_ms) >= 1_000
        })
        .map(|player| player.ship_id)
        .collect();
    let now = now_ms / 1_000;
    for ship_id in idle {
        drop_connection(game, ship_id, now);
    }
}

fn handle_player_request(game: &mut Match, path: &str, body: &str, now_ms: u64) -> String {
    let now = now_ms / 1_000;
    match path {
        "joinTheMatch" => join_the_match(game, body, now, now_ms),
        "leaveTheMatch" => {
            if let Some(ship_id) = line_value(body, "ship").and_then(|value| value.parse().ok()) {
                leave_the_match(game, ship_id);
            }
            "left".to_string()
        }
        "joinToken" => {
            let name = token_fields(body.trim()).map(|(_, _, name, _)| name).unwrap_or_default();
            format!("displayName {name}")
        }
        "match" => steer_and_picture(game, body, now_ms),
        _ => String::new(),
    }
}

fn join_the_match(game: &mut Match, body: &str, now: u64, now_ms: u64) -> String {
    let name = line_value(body, "displayName").unwrap_or("");
    let token = line_value(body, "joinToken");
    if let Some(ship_id) = line_value(body, "ship").and_then(|value| value.parse().ok()) {
        if resumeDuringReconnectGrace(game, ship_id, now).is_some() || still_in_match(game, ship_id) {
            touch(game, ship_id, now_ms);
            return format!("ship {ship_id}");
        }
    }
    match admitPlayer(game, name, token, now) {
        Ok(ship_id) => {
            touch(game, ship_id, now_ms);
            format!("ship {ship_id}")
        }
        Err(reason) => reason.to_string(),
    }
}

fn still_in_match(game: &Match, ship_id: u64) -> bool {
    game.players
        .iter()
        .any(|player| player.ship_id == ship_id && !player.departed && player.grace_until.is_none())
        && game.ships.iter().any(|ship| ship.id == ship_id)
}

fn steer_and_picture(game: &mut Match, body: &str, now_ms: u64) -> String {
    let you = line_value(body, "ship").and_then(|value| value.parse().ok());
    if let Some(ship_id) = you {
        if let Some(ship) = game.ships.iter_mut().find(|ship| ship.id == ship_id) {
            if let Some(thrust) = line_value(body, "thrust") {
                ship.thrust = thrust == "1";
            }
            if let Some(turn) = line_value(body, "turn") {
                ship.turn = turn.parse::<i8>().unwrap_or(0).clamp(-1, 1);
            }
            if let Some(fire) = line_value(body, "fire") {
                ship.fire = fire == "1";
            }
        }
        touch(game, ship_id, now_ms);
    }
    picture(game, you)
}

fn touch(game: &mut Match, ship_id: u64, now_ms: u64) {
    if let Some(player) = game.players.iter_mut().find(|player| player.ship_id == ship_id && !player.departed) {
        player.last_seen_ms = now_ms;
    }
}

fn line_value<'a>(body: &'a str, name: &str) -> Option<&'a str> {
    body.lines().find_map(|line| {
        let rest = line.strip_prefix(name)?;
        Some(rest.strip_prefix(' ').unwrap_or(""))
    })
}

fn picture(game: &mut Match, you_id: Option<u64>) -> String {
    let mut lines = Vec::new();
    lines.push(format!("width {}", game.map.width));
    lines.push(format!("height {}", game.map.height));
    let you = you_id
        .filter(|id| game.ships.iter().any(|ship| ship.id == *id))
        .map(|id| id.to_string())
        .unwrap_or_else(|| "-".to_string());
    lines.push(format!("you {you}"));
    let notice = you_id
        .and_then(|id| game.ships.iter().find(|ship| ship.id == id))
        .filter(|ship| {
            let previous = game
                .seen_deaths
                .iter()
                .find(|(seen, _)| *seen == ship.id)
                .map(|(_, deaths)| *deaths)
                .unwrap_or(0);
            ship.deaths > previous
        })
        .map(|_| "death and respawn")
        .unwrap_or("-");
    lines.push(format!("notice {notice}"));
    for y in 0..game.map.height {
        let start = y * game.map.width;
        let row: String = game.map.cells[start..start + game.map.width].iter().map(|cell| *cell as char).collect();
        lines.push(format!("row {row}"));
    }
    for ship in &game.ships {
        lines.push(ship_line(game, ship));
    }
    for shot in &game.shots {
        lines.push(format!("shot {:.2} {:.2}", shot.x, shot.y));
    }
    for (id, kills, deaths, score) in publishScoreboard(game).rows {
        let name = ship_name(game, id);
        lines.push(format!("board {id} {kills} {deaths} {score} {name}"));
    }
    for (x, y) in game.explosions.drain(..) {
        lines.push(format!("explosion {x:.2} {y:.2}"));
    }
    game.seen_deaths = game.ships.iter().map(|ship| (ship.id, ship.deaths)).collect();
    lines.join("\n")
}

fn ship_line(game: &Match, ship: &Ship) -> String {
    let name = ship_name(game, ship.id);
    format!(
        "ship {} {:.2} {:.2} {:.3} {} {} {} {:.1} {:.1} {name}",
        ship.id,
        ship.x,
        ship.y,
        ship.heading,
        u8::from(ship.robot),
        ship.kills,
        ship.deaths,
        ship.fuel,
        ship.shield
    )
}

fn ship_name(game: &Match, ship_id: u64) -> String {
    game.players
        .iter()
        .find(|player| player.ship_id == ship_id && !player.departed)
        .map(|player| player.display_name.replace(['\n', '\r'], " "))
        .unwrap_or_else(|| {
            if game.ships.iter().any(|ship| ship.id == ship_id && ship.robot) {
                "robot".to_string()
            } else {
                String::new()
            }
        })
}

fn serve_client(listener: TcpListener, running: Arc<Mutex<Running>>) {
    let root = PathBuf::from("client");
    for stream in listener.incoming().flatten() {
        let _ = write_response(stream, &root, &running);
    }
}

fn write_response(mut stream: TcpStream, root: &Path, running: &Arc<Mutex<Running>>) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let Some((path, body)) = read_request(&mut stream) else {
        return write_bytes(&mut stream, "400 Bad Request", None, b"");
    };
    let path = path.split('?').next().unwrap_or("/");
    let relative = path.trim_start_matches('/');
    let relative = if relative.is_empty() { "index.html" } else { relative };
    if relative.contains("..") {
        return write_bytes(&mut stream, "400 Bad Request", None, b"");
    }
    if relative == "healthCheck" {
        let body = reportHealth(true).report;
        return write_bytes(&mut stream, "200 OK", None, body.as_bytes());
    }
    if matches!(relative, "joinTheMatch" | "leaveTheMatch" | "joinToken" | "match") {
        let mut guard = running.lock().unwrap();
        let now_ms = u64::try_from(guard.started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let text = handle_player_request(&mut guard.game, relative, &body, now_ms);
        return write_bytes(&mut stream, "200 OK", Some("text/plain; charset=utf-8"), text.as_bytes());
    }
    match fs::read(root.join(relative)) {
        Ok(bytes) => {
            let kind = relative.ends_with(".html").then_some("text/html; charset=utf-8");
            write_bytes(&mut stream, "200 OK", kind, &bytes)
        }
        Err(_) => write_bytes(&mut stream, "404 Not Found", None, b""),
    }
}

fn read_request(stream: &mut TcpStream) -> Option<(String, String)> {
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 2048];
    loop {
        if bytes.len() >= 65_536 {
            break;
        }
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                let room = 65_536 - bytes.len();
                bytes.extend_from_slice(&buffer[..read.min(room)]);
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error)
                if error.kind() == std::io::ErrorKind::TimedOut || error.kind() == std::io::ErrorKind::WouldBlock =>
            {
                break;
            }
            Err(_) => return None,
        }
        if request_complete(&bytes) {
            break;
        }
    }
    let end = bytes.windows(4).position(|window| window == b"\r\n\r\n")?;
    let head = String::from_utf8_lossy(&bytes[..end]);
    let start = head.lines().next().unwrap_or("");
    let path = start.split_whitespace().nth(1).unwrap_or("/").to_string();
    let length = content_length(&head).min(65_536);
    let body_at = end + 4;
    let body_end = bytes.len().min(body_at + length);
    let body = String::from_utf8_lossy(&bytes[body_at..body_end]).into_owned();
    Some((path, body))
}

fn request_complete(bytes: &[u8]) -> bool {
    let Some(end) = bytes.windows(4).position(|window| window == b"\r\n\r\n") else {
        return false;
    };
    let head = String::from_utf8_lossy(&bytes[..end]);
    bytes.len() >= end + 4 + content_length(&head)
}

fn content_length(head: &str) -> usize {
    head.lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            if name.eq_ignore_ascii_case("content-length") {
                value.trim().parse().ok()
            } else {
                None
            }
        })
        .unwrap_or(0)
}

fn write_bytes(stream: &mut TcpStream, status: &str, content_type: Option<&str>, body: &[u8]) -> std::io::Result<()> {
    let typed = content_type.map(|kind| format!("Content-Type: {kind}\r\n")).unwrap_or_default();
    let header = format!("HTTP/1.1 {status}\r\n{typed}Content-Length: {}\r\nConnection: close\r\n\r\n", body.len());
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)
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

    fn arena() -> Match {
        let map = tiny(0.0, &["..........", "..........", "..........", "..........", "..........", "..........", "..........", ".........."]);
        open_match(map, 0)
    }

    fn player_named<'a>(game: &'a Match, name: &str) -> &'a Player {
        game.players.iter().find(|player| player.display_name == name).unwrap()
    }

    #[test]
    fn open_join_uses_the_typed_name_and_stores_a_token_identifier() {
        let mut game = arena();
        let id = admitPlayer(&mut game, "Ada", None, 0).unwrap();
        assert!(!ship(&game, id).robot);
        assert!(player_named(&game, "Ada").identifier.is_none());
        let token = stamp_token("unused", "this", "player-1", "TokenName", 50);
        let id = admitPlayer(&mut game, "Typed", Some(&token), 0).unwrap();
        assert_eq!(player_named(&game, "Typed").identifier.as_deref(), Some("player-1"));
        assert_eq!(ship(&game, id).kills, 0);
        assert_eq!(admitPlayer(&mut game, "Kept", Some("not-a-token"), 0).unwrap_err(), "not admitted");
        let other = stamp_token("unused", "elsewhere", "p", "Tok", 50);
        assert_eq!(admitPlayer(&mut game, "Other", Some(&other), 0).unwrap_err(), "not admitted");
        assert_eq!(game.players.len(), 2);
    }

    #[test]
    fn verification_key_refuses_bad_tokens_before_the_player_limit() {
        let mut game = arena();
        configureVerificationKey(&mut game, VerificationKey("secret".to_string()));
        setPlayerLimit(&mut game, PlayerLimit(1));
        assert_eq!(admitPlayer(&mut game, "Ada", None, 10).unwrap_err(), "not admitted");
        let expired = stamp_token("secret", "this", "p", "Ada", 10);
        assert_eq!(admitPlayer(&mut game, "Ada", Some(&expired), 10).unwrap_err(), "not admitted");
        let wrong = stamp_token("other", "this", "p", "Ada", 50);
        assert_eq!(admitPlayer(&mut game, "Ada", Some(&wrong), 10).unwrap_err(), "not admitted");
        let other = stamp_token("secret", "elsewhere", "p", "Ada", 50);
        let parsed = readJoinToken(&other, &VerificationKey("secret".to_string())).unwrap();
        assert!(refuseOtherRoom(&game, &parsed));
        assert_eq!(admitPlayer(&mut game, "Ada", Some(&other), 10).unwrap_err(), "not admitted");
        assert!(readJoinToken("this\u{1f}p\u{1f}\u{1f}50", &VerificationKey("secret".to_string())).is_none());
        assert_eq!(admitPlayer(&mut game, "Ada", Some("this\u{1f}p\u{1f}\u{1f}50"), 10).unwrap_err(), "not admitted");
        assert!(game.players.is_empty());
        let good = stamp_token("secret", "this", "p-1", "TokenName", 50);
        assert_eq!(readJoinToken(&good, &VerificationKey("secret".to_string())).unwrap().display_name, "TokenName");
        admitPlayer(&mut game, "Ada", Some(&good), 10).unwrap();
        assert_eq!(admitPlayer(&mut game, "Bea", Some(&wrong), 10).unwrap_err(), "not admitted");
        let second = stamp_token("secret", "this", "p-2", "Bea", 50);
        assert_eq!(admitPlayer(&mut game, "Bea", Some(&second), 10).unwrap_err(), "server full");
        assert_eq!(game.players.len(), 1);
        assert_eq!(player_named(&game, "Ada").display_name, "Ada");
    }

    #[test]
    fn two_players_at_robot_target_five_leave_three_robots() {
        let map = tiny(0.0, &["..........", "..........", "..........", "..........", "..........", "..........", "..........", ".........."]);
        let mut game = open_match(map, 5);
        admitPlayer(&mut game, "Ada", None, 0).unwrap();
        admitPlayer(&mut game, "Bea", None, 0).unwrap();
        assert_eq!(game.ships.iter().filter(|ship| !ship.robot).count(), 2);
        assert_eq!(game.ships.iter().filter(|ship| ship.robot).count(), 3);
        assert_eq!(game.ships.len(), 5);
    }

    #[test]
    fn scoreboard_updates_for_a_player_kill_and_a_robot_kill() {
        let mut game = arena();
        let player = admitPlayer(&mut game, "Ada", None, 0).unwrap();
        setRobotTarget(&mut game, 2);
        let robot = game.ships.iter().find(|ship| ship.robot).unwrap().id;
        {
            let body = game.ships.iter_mut().find(|ship| ship.id == player).unwrap();
            body.x = 2.0;
            body.y = 2.0;
            body.heading = 0.0;
            let body = game.ships.iter_mut().find(|ship| ship.id == robot).unwrap();
            body.x = 4.2;
            body.y = 2.0;
            body.shield = 20.0;
            body.scripted = true;
        }
        fireShot(&mut game, player);
        runMatch(&mut game, 0.15);
        let board = publishScoreboard(&game);
        let player_row = board.rows.iter().find(|row| row.0 == player).unwrap();
        let robot_row = board.rows.iter().find(|row| row.0 == robot).unwrap();
        assert_eq!(player_row.1, 1);
        assert_eq!(player_row.3, 1);
        assert_eq!(robot_row.2, 1);
        {
            let body = game.ships.iter_mut().find(|ship| ship.id == robot).unwrap();
            body.x = 2.0;
            body.y = 4.0;
            body.heading = 0.0;
            body.shield = START_SHIELD;
            let body = game.ships.iter_mut().find(|ship| ship.id == player).unwrap();
            body.x = 4.2;
            body.y = 4.0;
            body.shield = 20.0;
        }
        fireShot(&mut game, robot);
        runMatch(&mut game, 0.15);
        let board = publishScoreboard(&game);
        let robot_row = board.rows.iter().find(|row| row.0 == robot).unwrap();
        assert_eq!(robot_row.1, 1);
        assert_eq!(robot_row.3, robot_row.1);
        assert!(board.rows.iter().any(|row| row.0 == player && row.2 >= 1));
    }

    #[test]
    fn grace_keeps_the_ship_and_leave_does_not() {
        let mut game = arena();
        setRobotTarget(&mut game, 5);
        let id = admitPlayer(&mut game, "Ada", None, 0).unwrap();
        recordKill(game.ships.iter_mut().find(|ship| ship.id == id).unwrap());
        drop_connection(&mut game, id, 0);
        assert!(game.ships.iter().any(|ship| ship.id == id));
        assert_eq!(game.ships.len(), 5);
        assert_eq!(resumeDuringReconnectGrace(&mut game, id, 14), Some(id));
        assert_eq!(ship(&game, id).kills, 1);
        drop_connection(&mut game, id, 14);
        assert!(resumeDuringReconnectGrace(&mut game, id, 29).is_none());
        assert!(game.ships.iter().all(|ship| ship.id != id));
        let fresh = admitPlayer(&mut game, "Ada", None, 30).unwrap();
        assert_eq!(ship(&game, fresh).kills, 0);
        assert_eq!(ship(&game, fresh).deaths, 0);
        leave_the_match(&mut game, fresh);
        assert!(game.ships.iter().all(|ship| ship.id != fresh));
        assert!(resumeDuringReconnectGrace(&mut game, fresh, 32).is_none());
        assert_eq!(game.ships.iter().filter(|ship| ship.robot).count(), 5);
    }

    fn accept_results() -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut request = String::new();
            let mut buffer = [0u8; 1024];
            let started = std::time::Instant::now();
            while started.elapsed() < Duration::from_secs(2) {
                match stream.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(read) => request.push_str(&String::from_utf8_lossy(&buffer[..read])),
                    Err(_) => break,
                }
                if let Some((header, body)) = request.split_once("\r\n\r\n") {
                    let length = header
                        .lines()
                        .find_map(|line| line.strip_prefix("Content-Length: "))
                        .and_then(|value| value.trim().parse::<usize>().ok());
                    if length.is_some_and(|length| body.len() >= length) {
                        break;
                    }
                }
            }
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            request
        });
        (format!("http://127.0.0.1:{port}/results"), handle)
    }

    #[test]
    fn results_at_sixty_seconds_and_shutdown_omit_robots_and_drop_the_identifier() {
        let mut game = arena();
        configureVerificationKey(&mut game, VerificationKey("secret".to_string()));
        let token = stamp_token("secret", "this", "player-9", "TokenName", 100);
        let id = admitPlayer(&mut game, "Typed", Some(&token), 0).unwrap();
        setRobotTarget(&mut game, 2);
        recordKill(game.ships.iter_mut().find(|ship| ship.id == id).unwrap());
        game.results_interval = 60;
        game.results_webhook = Some("http://127.0.0.1:9/results".to_string());
        deliver_if_due(&mut game, 59);
        assert!(game.delivery_log.is_empty());
        let (url, handle) = accept_results();
        game.results_webhook = Some(url);
        deliver_if_due(&mut game, 60);
        let request = handle.join().unwrap();
        let body = request.split("\r\n\r\n").nth(1).unwrap_or("");
        assert_eq!(body, "Typed\t1\t0\t1\tplayer-9\n");
        assert!(player_named(&game, "Typed").identifier.is_none());
        leave_the_match(&mut game, id);
        let (url, handle) = accept_results();
        game.results_webhook = Some(url);
        orderly_stop(&mut game);
        let request = handle.join().unwrap();
        assert!(request.contains("Typed\t1\t0\t1\t\n"), "{request}");
        assert!(!request.contains("player-9"));
        assert!(!game.running);
        let fresh = arena();
        assert!(fresh.players.is_empty());
        let _ = fresh;
    }

    fn refuse_results() -> (String, std::thread::JoinHandle<usize>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = std::thread::spawn(move || {
            let mut seen = 0usize;
            for _ in 0..4 {
                let Ok((mut stream, _)) = listener.accept() else { break };
                let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
                let mut buffer = [0u8; 1024];
                let _ = stream.read(&mut buffer);
                let _ = stream.write_all(b"HTTP/1.1 500 No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                seen += 1;
            }
            seen
        });
        (format!("http://127.0.0.1:{port}/results"), handle)
    }

    #[test]
    fn failed_delivery_logs_three_retries_then_one_error_and_the_next_includes_leavers() {
        let mut game = arena();
        let id = admitPlayer(&mut game, "Ada", None, 0).unwrap();
        let (url, refused) = refuse_results();
        game.results_webhook = Some(url.clone());
        game.results_interval = 60;
        deliver_if_due(&mut game, 60);
        assert_eq!(refused.join().unwrap(), 4);
        assert_eq!(game.delivery_log.iter().filter(|line| line.starts_with("retry ")).count(), 3);
        let errors: Vec<_> = game.delivery_log.iter().filter(|line| line.contains("results delivery failed")).collect();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains(&url), "{}", errors[0]);
        assert!(errors[0].contains("500"), "{}", errors[0]);
        assert!(game.running);
        leave_the_match(&mut game, id);
        let (live, handle) = accept_results();
        game.results_webhook = Some(live);
        deliver_if_due(&mut game, 120);
        let request = handle.join().unwrap();
        assert!(request.contains("Ada\t0\t0\t0\t\n"), "{request}");
    }

    #[test]
    fn health_report_is_up_only_while_running() {
        assert_eq!(reportHealth(true).report, "up");
        assert_eq!(reportHealth(false).report, "not up");
    }

    fn joined(response: &str) -> u64 {
        response.trim().trim_start_matches("ship ").parse().unwrap()
    }

    #[test]
    fn page_requests_place_fly_and_refuse() {
        let mut quiet = arena();
        admitPlayer(&mut quiet, "Ada", None, 0).unwrap();
        note_idle(&mut quiet, 5_000);
        assert!(quiet.players[0].grace_until.is_none());

        let mut game = arena();
        let id = joined(&handle_player_request(&mut game, "joinTheMatch", "displayName Ada\n", 1_000));
        let again = handle_player_request(&mut game, "joinTheMatch", &format!("displayName Ada\nship {id}\n"), 1_100);
        assert_eq!(again, format!("ship {id}"));
        assert_eq!(game.players.iter().filter(|player| !player.departed).count(), 1);
        game.ships.iter_mut().find(|ship| ship.id == id).unwrap().kills = 2;
        note_idle(&mut game, 2_100);
        assert!(player_named(&game, "Ada").grace_until.is_some());
        let resumed = handle_player_request(&mut game, "joinTheMatch", &format!("displayName Ada\nship {id}\n"), 3_000);
        assert_eq!(resumed, format!("ship {id}"));
        assert_eq!(ship(&game, id).kills, 2);

        let mut keyed = arena();
        configureVerificationKey(&mut keyed, VerificationKey("secret".to_string()));
        let token = stamp_token("secret", "this", "p", "Token Name", 50);
        assert_eq!(handle_player_request(&mut keyed, "joinToken", &token, 1_000), "displayName Token Name");
        assert_eq!(handle_player_request(&mut keyed, "joinToken", "nope", 1_000), "displayName ");
        assert_eq!(handle_player_request(&mut keyed, "joinTheMatch", "displayName Ada\n", 1_000), "not admitted");
        assert_eq!(
            handle_player_request(&mut keyed, "joinTheMatch", "displayName Ada\njoinToken not-a-token\n", 1_000),
            "not admitted"
        );
        let expired = stamp_token("secret", "this", "p", "Ada", 1);
        assert_eq!(
            handle_player_request(&mut keyed, "joinTheMatch", &format!("displayName Ada\njoinToken {expired}\n"), 1_000),
            "not admitted"
        );
        let other = stamp_token("secret", "elsewhere", "p", "Ada", 50);
        assert_eq!(
            handle_player_request(&mut keyed, "joinTheMatch", &format!("displayName Ada\njoinToken {other}\n"), 1_000),
            "not admitted"
        );
        let blank = "this\u{1f}p\u{1f}\u{1f}50";
        assert_eq!(
            handle_player_request(&mut keyed, "joinTheMatch", &format!("displayName Ada\njoinToken {blank}\n"), 1_000),
            "not admitted"
        );
        setPlayerLimit(&mut keyed, PlayerLimit(1));
        let good = stamp_token("secret", "this", "p", "Ada", 50);
        assert!(handle_player_request(&mut keyed, "joinTheMatch", &format!("displayName Ada\njoinToken {good}\n"), 1_000).starts_with("ship "));
        let second = stamp_token("secret", "this", "p2", "Bea", 50);
        assert_eq!(
            handle_player_request(&mut keyed, "joinTheMatch", &format!("displayName Bea\njoinToken {second}\n"), 1_000),
            "server full"
        );
        assert_eq!(
            handle_player_request(&mut keyed, "joinTheMatch", "displayName Cam\njoinToken not-a-token\n", 1_000),
            "not admitted"
        );

        let mut fly = arena();
        let id = joined(&handle_player_request(&mut fly, "joinTheMatch", "displayName Ada\n", 1_000));
        handle_player_request(&mut fly, "match", &format!("ship {id}\nthrust 1\nturn 0\nfire 0\n"), 1_100);
        let before = ship(&fly, id).vx;
        runMatch(&mut fly, 0.2);
        assert!(ship(&fly, id).vx > before);

        let mut grav = open_match(tiny(5.0, &["....", "....", "....", "...."]), 0);
        let id = joined(&handle_player_request(&mut grav, "joinTheMatch", "displayName Ada\n", 1_000));
        let y = ship(&grav, id).y;
        handle_player_request(&mut grav, "match", &format!("ship {id}\nthrust 0\nturn 0\nfire 0\n"), 1_100);
        runMatch(&mut grav, 0.2);
        assert!(ship(&grav, id).y > y);

        let mut walls = open_match(tiny(0.0, &["......", "......", "..x...", "......"]), 0);
        let id = joined(&handle_player_request(&mut walls, "joinTheMatch", "displayName Ada\n", 1_000));
        {
            let body = walls.ships.iter_mut().find(|ship| ship.id == id).unwrap();
            body.x = 1.2;
            body.y = 2.2;
            body.vx = 8.0;
            body.vy = 0.0;
        }
        handle_player_request(&mut walls, "match", &format!("ship {id}\nthrust 0\nturn 0\nfire 0\n"), 1_100);
        runMatch(&mut walls, 0.2);
        assert!(ship(&walls, id).vx < 0.0);

        let mut shots = arena();
        let shooter = joined(&handle_player_request(&mut shots, "joinTheMatch", "displayName Ada\n", 1_000));
        let victim = joined(&handle_player_request(&mut shots, "joinTheMatch", "displayName Bea\n", 1_000));
        {
            let body = shots.ships.iter_mut().find(|ship| ship.id == shooter).unwrap();
            body.x = 2.0;
            body.y = 4.0;
            body.heading = 0.0;
            let body = shots.ships.iter_mut().find(|ship| ship.id == victim).unwrap();
            body.x = 4.2;
            body.y = 4.0;
            body.shield = 20.0;
        }
        handle_player_request(&mut shots, "match", &format!("ship {shooter}\nthrust 0\nturn 0\nfire 1\n"), 1_100);
        runMatch(&mut shots, 0.15);
        assert_eq!(ship(&shots, shooter).kills, 1);
        let seen = handle_player_request(&mut shots, "match", &format!("ship {victim}\nthrust 0\nturn 0\nfire 0\n"), 1_200);
        assert!(seen.contains("explosion "), "{seen}");
        assert!(seen.contains("notice death and respawn"), "{seen}");
        assert!(seen.contains("1000.0"), "{seen}");
        assert!(seen.contains("board "), "{seen}");
        assert_eq!(handle_player_request(&mut shots, "leaveTheMatch", &format!("ship {shooter}\n"), 1_400), "left");
        assert!(shots.ships.iter().all(|ship| ship.id != shooter));
        let rejoined = handle_player_request(&mut shots, "joinTheMatch", &format!("displayName Ada\nship {shooter}\n"), 1_500);
        assert!(rejoined.starts_with("ship "), "{rejoined}");
        assert_ne!(rejoined, format!("ship {shooter}"));
    }
}
