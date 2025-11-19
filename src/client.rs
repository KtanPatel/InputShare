use tokio::net::TcpStream;
use tokio::io::{AsyncBufReadExt, BufReader};
use rdev::{simulate, Button, EventType, Key};

use crate::protocol::InputEvent;

pub async fn discover_and_connect(_port: u16, password: Option<String>) {
    use mdns_sd::{ServiceDaemon, ServiceEvent};
    use std::time::Duration;
    
    let mdns = ServiceDaemon::new().expect("Failed to create mDNS daemon");
    let service_type = "_inputshare._tcp.local.";
    
    let receiver = mdns.browse(service_type).expect("Failed to browse mDNS");
    
    println!("Searching for InputShare servers (timeout: 10s)...");
    println!("If no server found, use: inputshare client --host <server-ip>\n");
    
    let timeout = Duration::from_secs(10);
    let start = std::time::Instant::now();
    
    loop {
        if start.elapsed() > timeout {
            eprintln!("\nTimeout: No servers found after 10 seconds.");
            eprintln!("Use manual connection: inputshare client --host <server-ip>");
            return;
        }
        
        match receiver.recv_timeout(Duration::from_millis(500)) {
            Ok(event) => {
                match event {
                    ServiceEvent::ServiceResolved(info) => {
                        println!("\nFound server: {}", info.get_fullname());
                        if let Some(addr) = info.get_addresses().iter().next() {
                            let host = addr.to_string();
                            let port = info.get_port();
                            println!("Connecting to {}:{}...", host, port);
                            run(&host, port, password).await;
                            return;
                        }
                    }
                    ServiceEvent::SearchStarted(_) => {
                        println!("mDNS search started...");
                    }
                    _ => {}
                }
            }
            Err(_) => {
                continue;
            }
        }
    }
}

pub async fn run(host: &str, port: u16, password: Option<String>) {
    let addr = format!("{}:{}", host, port);
    
    match TcpStream::connect(&addr).await {
        Ok(mut stream) => {
            println!("Connected to server at {}", addr);
            
            if let Some(pwd) = password {
                if !authenticate(&mut stream, pwd).await {
                    eprintln!("Authentication failed. Disconnecting.");
                    return;
                }
                println!("Authentication successful");
            }
            
            handle_events(stream).await;
        }
        Err(e) => {
            eprintln!("Failed to connect to {}: {}", addr, e);
        }
    }
}

async fn authenticate(stream: &mut TcpStream, password: String) -> bool {
    use tokio::io::{AsyncWriteExt, AsyncBufReadExt, BufReader};
    use crate::protocol::AuthMessage;

    let auth_msg = AuthMessage::Auth { password };
    let auth_json = format!("{}\n", serde_json::to_string(&auth_msg).unwrap());
    
    if stream.write_all(auth_json.as_bytes()).await.is_err() {
        return false;
    }

    let mut reader = BufReader::new(stream);
    let mut response = String::new();
    
    match tokio::time::timeout(
        tokio::time::Duration::from_secs(5),
        reader.read_line(&mut response)
    ).await {
        Ok(Ok(_)) => {
            if let Ok(auth_response) = serde_json::from_str::<AuthMessage>(&response) {
                matches!(auth_response, AuthMessage::AuthOk)
            } else {
                false
            }
        }
        _ => false,
    }
}

async fn handle_events(stream: TcpStream) {
    let reader = BufReader::new(stream);
    let mut lines = reader.lines();

    while let Ok(Some(line)) = lines.next_line().await {
        if let Ok(event) = InputEvent::from_json(&line) {
            tokio::task::spawn_blocking(move || {
                simulate_event(event);
            });
        }
    }
}

fn simulate_event(event: InputEvent) {
    let result = match event {
        InputEvent::KeyPress { code } => {
            if let Some(key) = parse_key(&code) {
                simulate(&EventType::KeyPress(key))
            } else {
                Ok(())
            }
        }
        InputEvent::KeyRelease { code } => {
            if let Some(key) = parse_key(&code) {
                simulate(&EventType::KeyRelease(key))
            } else {
                Ok(())
            }
        }
        InputEvent::MouseMove { x, y } => {
            simulate(&EventType::MouseMove { x: x as f64, y: y as f64 })
        }
        InputEvent::MousePress { button } => {
            if let Some(btn) = parse_button(&button) {
                simulate(&EventType::ButtonPress(btn))
            } else {
                Ok(())
            }
        }
        InputEvent::MouseRelease { button } => {
            if let Some(btn) = parse_button(&button) {
                simulate(&EventType::ButtonRelease(btn))
            } else {
                Ok(())
            }
        }
        InputEvent::MouseWheel { delta_x, delta_y } => {
            simulate(&EventType::Wheel { 
                delta_x: delta_x as i64, 
                delta_y: delta_y as i64 
            })
        }
        InputEvent::GamepadButton { .. } | InputEvent::GamepadAxis { .. } => {
            Ok(())
        }
    };

    if let Err(e) = result {
        eprintln!("Simulation error: {:?}", e);
    }
}

fn parse_key(s: &str) -> Option<Key> {
    match s {
        "KeyA" => Some(Key::KeyA),
        "KeyB" => Some(Key::KeyB),
        "KeyC" => Some(Key::KeyC),
        "KeyD" => Some(Key::KeyD),
        "KeyE" => Some(Key::KeyE),
        "KeyF" => Some(Key::KeyF),
        "KeyG" => Some(Key::KeyG),
        "KeyH" => Some(Key::KeyH),
        "KeyI" => Some(Key::KeyI),
        "KeyJ" => Some(Key::KeyJ),
        "KeyK" => Some(Key::KeyK),
        "KeyL" => Some(Key::KeyL),
        "KeyM" => Some(Key::KeyM),
        "KeyN" => Some(Key::KeyN),
        "KeyO" => Some(Key::KeyO),
        "KeyP" => Some(Key::KeyP),
        "KeyQ" => Some(Key::KeyQ),
        "KeyR" => Some(Key::KeyR),
        "KeyS" => Some(Key::KeyS),
        "KeyT" => Some(Key::KeyT),
        "KeyU" => Some(Key::KeyU),
        "KeyV" => Some(Key::KeyV),
        "KeyW" => Some(Key::KeyW),
        "KeyX" => Some(Key::KeyX),
        "KeyY" => Some(Key::KeyY),
        "KeyZ" => Some(Key::KeyZ),
        "Num0" => Some(Key::Num0),
        "Num1" => Some(Key::Num1),
        "Num2" => Some(Key::Num2),
        "Num3" => Some(Key::Num3),
        "Num4" => Some(Key::Num4),
        "Num5" => Some(Key::Num5),
        "Num6" => Some(Key::Num6),
        "Num7" => Some(Key::Num7),
        "Num8" => Some(Key::Num8),
        "Num9" => Some(Key::Num9),
        "Return" => Some(Key::Return),
        "Escape" => Some(Key::Escape),
        "Backspace" => Some(Key::Backspace),
        "Tab" => Some(Key::Tab),
        "Space" => Some(Key::Space),
        "UpArrow" => Some(Key::UpArrow),
        "DownArrow" => Some(Key::DownArrow),
        "LeftArrow" => Some(Key::LeftArrow),
        "RightArrow" => Some(Key::RightArrow),
        "Delete" => Some(Key::Delete),
        "Home" => Some(Key::Home),
        "End" => Some(Key::End),
        "PageUp" => Some(Key::PageUp),
        "PageDown" => Some(Key::PageDown),
        "ControlLeft" => Some(Key::ControlLeft),
        "ShiftLeft" => Some(Key::ShiftLeft),
        "Alt" => Some(Key::Alt),
        "MetaLeft" => Some(Key::MetaLeft),
        "ControlRight" => Some(Key::ControlRight),
        "ShiftRight" => Some(Key::ShiftRight),
        "AltGr" => Some(Key::AltGr),
        "MetaRight" => Some(Key::MetaRight),
        _ => None,
    }
}

fn parse_button(s: &str) -> Option<Button> {
    match s {
        "Left" => Some(Button::Left),
        "Right" => Some(Button::Right),
        "Middle" => Some(Button::Middle),
        _ => None,
    }
}
