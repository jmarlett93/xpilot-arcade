use std::io::{BufRead, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
}

fn game_binary() -> std::path::PathBuf {
    let mut dir = std::env::current_exe().unwrap();
    loop {
        dir = dir.parent().unwrap().to_path_buf();
        let candidate = dir.join("xpilot-arcade");
        if candidate.is_file() {
            return candidate;
        }
    }
}

#[test]
fn one_command_prints_a_url_and_a_bad_map_names_the_file() {
    let binary = game_binary();
    let map = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/maps/teamcup.xp");
    let root = std::env::temp_dir().join("xpilot-arcade-client-check");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("client")).unwrap();
    std::fs::write(root.join("client/index.html"), b"ship").unwrap();
    let mut child = Command::new(&binary)
        .current_dir(&root)
        .arg("--classicMap")
        .arg(&map)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = std::io::BufReader::new(stdout);
        let mut line = String::new();
        let _ = reader.read_line(&mut line);
        let _ = sender.send(line);
    });
    let line = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(line.starts_with("http://127.0.0.1:"), "{line}");
    let port = line.trim().trim_start_matches("http://127.0.0.1:").trim_end_matches('/');
    let mut stream = TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut response = String::new();
    let _ = stream.read_to_string(&mut response);
    assert!(response.contains("200"), "{response}");
    assert!(response.contains("ship"), "{response}");
    let mut missing = TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
    missing.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    missing
        .write_all(b"GET /missing HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut missing_response = String::new();
    let _ = missing.read_to_string(&mut missing_response);
    assert!(missing_response.contains("404"), "{missing_response}");
    let mut health = TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
    health.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    health
        .write_all(b"GET /healthCheck HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut health_response = String::new();
    let _ = health.read_to_string(&mut health_response);
    assert!(health_response.contains("up"), "{health_response}");
    assert!(!health_response.contains("not up"), "{health_response}");
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&root);

    let broken = Command::new(&binary)
        .arg("--classicMap")
        .arg("missing-classic-map.xp")
        .output()
        .unwrap();
    assert!(!broken.status.success());
    let stderr = String::from_utf8_lossy(&broken.stderr);
    assert!(stderr.contains("missing-classic-map.xp"), "{stderr}");
}

#[test]
fn health_check_stops_reporting_up_after_an_orderly_stop() {
    let map = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/maps/teamcup.xp");
    let mut child = Command::new(game_binary())
        .arg("--classicMap")
        .arg(&map)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = std::io::BufReader::new(stdout);
        let mut line = String::new();
        let _ = reader.read_line(&mut line);
        let _ = sender.send(line);
    });
    let line = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
    let port = line.trim().trim_start_matches("http://127.0.0.1:").trim_end_matches('/');
    let mut stream = TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    stream
        .write_all(b"GET /healthCheck HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut response = String::new();
    let _ = stream.read_to_string(&mut response);
    assert!(response.contains("\r\n\r\nup"), "{response}");
    let _ = unsafe { kill(child.id() as i32, 15) };
    let mut stopped = false;
    for _ in 0..40 {
        if child.try_wait().unwrap().is_some() {
            stopped = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(stopped);
    let address: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
    assert!(TcpStream::connect_timeout(&address, Duration::from_millis(200)).is_err());
}
