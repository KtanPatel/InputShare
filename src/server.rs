use tokio::net::{TcpListener, TcpStream};
use tokio::io::AsyncWriteExt;
use tokio::sync::broadcast;
use rdev::{listen, Event, EventType, Key};
use gilrs::{Gilrs, EventType as GilrsEventType};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::collections::HashMap;

use crate::protocol::InputEvent;

type ClientRegistry = Arc<Mutex<HashMap<usize, std::net::SocketAddr>>>;

pub async fn run(port: u16, password: Option<String>) {
    let (tx, _) = broadcast::channel::<String>(1000);
    let tx = Arc::new(tx);
    let enabled = Arc::new(AtomicBool::new(false));
    let password = Arc::new(password);
    let active_client = Arc::new(AtomicUsize::new(0));
    let client_registry: ClientRegistry = Arc::new(Mutex::new(HashMap::new()));
    let next_client_id = Arc::new(AtomicUsize::new(1));

    let listener = TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .expect("Failed to bind server");

    let local_ip = local_ip_address::local_ip().unwrap_or_else(|_| "0.0.0.0".parse().unwrap());
    println!("Server listening on {}:{}", local_ip, port);
    
    tokio::task::spawn_blocking(move || {
        advertise_service(port);
    });
    
    if password.is_some() {
        println!("Clients can connect using: inputshare client --password YOUR_PASSWORD");
    } else {
        println!("Clients can connect using: inputshare client");
    }
    println!("Or manually: inputshare client -h {}", local_ip);
    println!("\nHotkeys:");
    println!("  Ctrl+Shift+F12 - Toggle sharing on/off");
    println!("  Ctrl+Shift+Tab - Switch to next client");
    println!("\nStatus: DISABLED (press hotkey to enable)");
    println!("Active Client: ALL (broadcast mode)\n");

    let tx_clone = tx.clone();
    let enabled_clone = enabled.clone();
    let active_client_clone = active_client.clone();
    let client_registry_clone = client_registry.clone();
    tokio::spawn(async move {
        capture_input(tx_clone, enabled_clone, active_client_clone, client_registry_clone).await;
    });

    let tx_clone = tx.clone();
    let enabled_clone = enabled.clone();
    let active_client_clone = active_client.clone();
    tokio::spawn(async move {
        capture_gamepad(tx_clone, enabled_clone, active_client_clone).await;
    });

    loop {
        let (socket, addr) = listener.accept().await.expect("Failed to accept connection");
        let client_id = next_client_id.fetch_add(1, Ordering::Relaxed);
        println!("Client #{} attempting connection: {}", client_id, addr);
        
        client_registry.lock().unwrap().insert(client_id, addr);
        
        let rx = tx.subscribe();
        let password_clone = password.clone();
        let active_client_clone = active_client.clone();
        let client_registry_clone = client_registry.clone();
        tokio::spawn(async move {
            handle_client(socket, rx, password_clone, addr, client_id, active_client_clone).await;
            client_registry_clone.lock().unwrap().remove(&client_id);
            println!("Client #{} ({}) disconnected", client_id, addr);
        });
    }
}

async fn handle_client(
    mut socket: TcpStream,
    mut rx: broadcast::Receiver<String>,
    password: Arc<Option<String>>,
    addr: std::net::SocketAddr,
    client_id: usize,
    active_client: Arc<AtomicUsize>,
) {
    use tokio::io::{AsyncBufReadExt, BufReader};
    use crate::protocol::AuthMessage;

    if let Some(expected_password) = password.as_ref() {
        let mut reader = BufReader::new(&mut socket);
        let mut auth_line = String::new();
        
        match tokio::time::timeout(
            tokio::time::Duration::from_secs(5),
            reader.read_line(&mut auth_line)
        ).await {
            Ok(Ok(_)) => {
                if let Ok(auth_msg) = serde_json::from_str::<AuthMessage>(&auth_line) {
                    match auth_msg {
                        AuthMessage::Auth { password: client_password } => {
                            if &client_password == expected_password {
                                let response = format!("{}\n", serde_json::to_string(&AuthMessage::AuthOk).unwrap());
                                if socket.write_all(response.as_bytes()).await.is_err() {
                                    println!("Client {} disconnected during auth", addr);
                                    return;
                                }
                                println!("Client #{} ({}) authenticated successfully", client_id, addr);
                            } else {
                                let response = format!("{}\n", serde_json::to_string(&AuthMessage::AuthFailed).unwrap());
                                let _ = socket.write_all(response.as_bytes()).await;
                                println!("Client #{} ({}) authentication FAILED (wrong password)", client_id, addr);
                                return;
                            }
                        }
                        _ => {
                            println!("Client #{} ({}) sent invalid auth message", client_id, addr);
                            return;
                        }
                    }
                } else {
                    println!("Client #{} ({}) sent malformed auth", client_id, addr);
                    return;
                }
            }
            _ => {
                println!("Client #{} ({}) auth timeout", client_id, addr);
                return;
            }
        }
    } else {
        println!("Client #{} ({}) connected (no auth required)", client_id, addr);
    }

    while let Ok(msg) = rx.recv().await {
        let active = active_client.load(Ordering::Relaxed);
        if active == 0 || active == client_id {
            let data = format!("{}\n", msg);
            if socket.write_all(data.as_bytes()).await.is_err() {
                break;
            }
        }
    }
}

async fn capture_input(
    tx: Arc<broadcast::Sender<String>>, 
    enabled: Arc<AtomicBool>,
    active_client: Arc<AtomicUsize>,
    client_registry: ClientRegistry,
) {
    let mut ctrl_pressed = false;
    let mut shift_pressed = false;

    let callback = move |event: Event| {
        match event.event_type {
            EventType::KeyPress(Key::ControlLeft) | EventType::KeyPress(Key::ControlRight) => {
                ctrl_pressed = true;
            }
            EventType::KeyRelease(Key::ControlLeft) | EventType::KeyRelease(Key::ControlRight) => {
                ctrl_pressed = false;
            }
            EventType::KeyPress(Key::ShiftLeft) | EventType::KeyPress(Key::ShiftRight) => {
                shift_pressed = true;
            }
            EventType::KeyRelease(Key::ShiftLeft) | EventType::KeyRelease(Key::ShiftRight) => {
                shift_pressed = false;
            }
            EventType::KeyPress(Key::F12) => {
                if ctrl_pressed && shift_pressed {
                    let new_state = !enabled.load(Ordering::Relaxed);
                    enabled.store(new_state, Ordering::Relaxed);
                    println!("\n[HOTKEY] Sharing {}", if new_state { "ENABLED" } else { "DISABLED" });
                    return;
                }
            }
            EventType::KeyPress(Key::Tab) => {
                if ctrl_pressed && shift_pressed {
                    let registry = client_registry.lock().unwrap();
                    let client_ids: Vec<usize> = registry.keys().copied().collect();
                    
                    if client_ids.is_empty() {
                        println!("\n[HOTKEY] No clients connected");
                        return;
                    }
                    
                    let current = active_client.load(Ordering::Relaxed);
                    let next = if current == 0 {
                        client_ids[0]
                    } else {
                        let pos = client_ids.iter().position(|&id| id == current);
                        match pos {
                            Some(idx) if idx + 1 < client_ids.len() => client_ids[idx + 1],
                            _ => 0,
                        }
                    };
                    
                    active_client.store(next, Ordering::Relaxed);
                    
                    if next == 0 {
                        println!("\n[HOTKEY] Switched to ALL clients (broadcast mode)");
                    } else {
                        let addr = registry.get(&next).unwrap();
                        println!("\n[HOTKEY] Switched to Client #{} ({})", next, addr);
                    }
                    return;
                }
            }
            _ => {}
        }

        if !enabled.load(Ordering::Relaxed) {
            return;
        }

        let input_event = match event.event_type {
            EventType::KeyPress(key) => Some(InputEvent::KeyPress { code: format!("{:?}", key) }),
            EventType::KeyRelease(key) => Some(InputEvent::KeyRelease { code: format!("{:?}", key) }),
            EventType::ButtonPress(button) => Some(InputEvent::MousePress { button: format!("{:?}", button) }),
            EventType::ButtonRelease(button) => Some(InputEvent::MouseRelease { button: format!("{:?}", button) }),
            EventType::MouseMove { x, y } => Some(InputEvent::MouseMove { x: x as i32, y: y as i32 }),
            EventType::Wheel { delta_x, delta_y } => Some(InputEvent::MouseWheel { 
                delta_x: delta_x as i32, 
                delta_y: delta_y as i32 
            }),
        };

        if let Some(evt) = input_event {
            let _ = tx.send(evt.to_json());
        }
    };

    if let Err(error) = listen(callback) {
        eprintln!("Error capturing input: {:?}", error);
    }
}

fn advertise_service(port: u16) {
    use mdns_sd::{ServiceDaemon, ServiceInfo};
    
    match ServiceDaemon::new() {
        Ok(mdns) => {
            let service_type = "_inputshare._tcp.local.";
            let instance_name = "InputShare Server";
            let host_name = format!("{}.local.", hostname::get().unwrap_or_else(|_| "inputshare".into()).to_string_lossy());
            
            match ServiceInfo::new(
                service_type,
                instance_name,
                &host_name,
                "",
                port,
                None,
            ) {
                Ok(service) => {
                    match mdns.register(service) {
                        Ok(_) => {
                            println!("mDNS service advertised: {}", instance_name);
                            loop {
                                std::thread::sleep(std::time::Duration::from_secs(60));
                            }
                        }
                        Err(e) => {
                            eprintln!("Warning: Failed to register mDNS service: {}", e);
                            eprintln!("Auto-discovery disabled. Clients must use --host flag.");
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Warning: Failed to create mDNS service info: {}", e);
                    eprintln!("Auto-discovery disabled. Clients must use --host flag.");
                }
            }
        }
        Err(e) => {
            eprintln!("Warning: Failed to create mDNS daemon: {}", e);
            eprintln!("Auto-discovery disabled. Clients must use --host flag.");
        }
    }
}

async fn capture_gamepad(tx: Arc<broadcast::Sender<String>>, enabled: Arc<AtomicBool>, _active_client: Arc<AtomicUsize>) {
    let mut gilrs = Gilrs::new().expect("Failed to initialize gamepad support");
    
    loop {
        if !enabled.load(Ordering::Relaxed) {
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
            continue;
        }

        while let Some(event) = gilrs.next_event() {
            let input_event = match event.event {
                GilrsEventType::ButtonPressed(button, _) => {
                    Some(InputEvent::GamepadButton { 
                        id: event.id.into(), 
                        button: unsafe { std::mem::transmute::<_, u16>(button) } as u32, 
                        pressed: true 
                    })
                }
                GilrsEventType::ButtonReleased(button, _) => {
                    Some(InputEvent::GamepadButton { 
                        id: event.id.into(), 
                        button: unsafe { std::mem::transmute::<_, u16>(button) } as u32, 
                        pressed: false 
                    })
                }
                GilrsEventType::AxisChanged(axis, value, _) => {
                    Some(InputEvent::GamepadAxis { 
                        id: event.id.into(), 
                        axis: unsafe { std::mem::transmute::<_, u16>(axis) } as u32, 
                        value 
                    })
                }
                _ => None,
            };

            if let Some(evt) = input_event {
                let _ = tx.send(evt.to_json());
            }
        }
        tokio::time::sleep(tokio::time::Duration::from_millis(1)).await;
    }
}
