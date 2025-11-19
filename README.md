# InputShare

[![Build and Test](https://github.com/KtanPatel/InputShare/actions/workflows/build.yml/badge.svg)](https://github.com/KtanPatel/InputShare/actions/workflows/build.yml)
[![Release](https://github.com/KtanPatel/InputShare/actions/workflows/release.yml/badge.svg)](https://github.com/KtanPatel/InputShare/actions/workflows/release.yml)

Cross-platform input device sharing over local network. Share keyboard, mouse, and gamepad between multiple systems with minimal latency.

## Features

- **Keyboard sharing** - Full keyboard input capture and simulation
- **Mouse sharing** - Movement, clicks, and scroll wheel
- **Gamepad sharing** - Xbox, PlayStation, and generic controllers
- **Low latency** - Optimized for gaming (< 5ms on wired network)
- **Multi-client** - Share to multiple systems simultaneously
- **Cross-platform** - Windows, Linux, macOS
- **Hotkey toggle** - Enable/disable sharing with Ctrl+Shift+F12
- **Client switching** - Switch between clients with Ctrl+Shift+Tab
- **Authentication** - Password protection for secure connections
- **Auto-discovery** - Automatically find servers (experimental, may not work on Windows)

## Download

### Pre-built Binaries

Download the latest release for your platform:

- **Windows**: [inputshare-windows-x64.exe](https://github.com/KtanPatel/InputShare/releases/latest)
- **Linux**: [inputshare-linux-x64](https://github.com/KtanPatel/InputShare/releases/latest)
- **macOS Intel**: [inputshare-macos-x64](https://github.com/KtanPatel/InputShare/releases/latest)
- **macOS Apple Silicon**: [inputshare-macos-arm64](https://github.com/KtanPatel/InputShare/releases/latest)

### Build from Source

**Prerequisites:**
- Rust toolchain (install from https://rustup.rs/)
- Administrator/root privileges (required for input simulation)

**Windows:**
```bash
build.bat
```

**Linux/macOS:**
```bash
chmod +x build.sh
./build.sh
```

Binary will be in `target/release/inputshare` (or `inputshare.exe` on Windows)

## Usage

### Server (Host Machine)

Run on the machine with physical devices:

```bash
inputshare server
```

Or specify custom port:

```bash
inputshare server --port 8080
```

**With Authentication (Recommended):**
```bash
inputshare server --password mySecurePassword123
```

**Hotkey Control:**
- Press `Ctrl+Shift+F12` to toggle sharing on/off
- Press `Ctrl+Shift+Tab` to switch between clients
- Server starts with sharing DISABLED by default
- Default mode: Broadcast to ALL clients
- Switch mode: Send input to one client at a time

### Client (Receiver Machine)

Run on machines that will receive input:

**Manual connection (Recommended):**
```bash
inputshare client --host 192.168.1.100
```

**With authentication:**
```bash
inputshare client --host 192.168.1.100 --password mySecurePassword123
```

**Auto-discover (Experimental - may not work on Windows):**
```bash
inputshare client
```

Replace `192.168.1.100` with your server's IP address (shown when server starts).

**Note:** Auto-discovery uses mDNS which is often blocked by Windows Firewall. Manual connection is more reliable.

## Platform-Specific Notes

### Windows
- Run as Administrator (required for input simulation)
- Windows Defender may prompt for network access
- Auto-discovery may not work due to firewall - use manual connection with `--host`

### Linux
- Run with sudo: `sudo ./inputshare server`
- Or add user to `input` group: `sudo usermod -a -G input $USER`

### macOS
- Grant Accessibility permissions in System Preferences
- Grant Input Monitoring permissions

## Network Requirements

- **Wired Ethernet recommended** for gaming (1-2ms latency)
- WiFi works but adds 10-30ms latency
- Ensure firewall allows TCP connections on chosen port (default 7878)

## Architecture

- **Protocol**: TCP with JSON messages
- **Server**: Captures input events and broadcasts to all connected clients
- **Client**: Receives events and simulates them locally
- **Async**: Tokio runtime for handling multiple clients efficiently

## Client Switching

The server can operate in two modes:

1. **Broadcast Mode (Default)**: All connected clients receive input simultaneously
2. **Selective Mode**: Only one client receives input at a time

Press `Ctrl+Shift+Tab` on the server to cycle through:
- Client #1 → Client #2 → Client #3 → ALL (broadcast) → Client #1...

The server console shows which client is currently active.

## Future Enhancements

- [x] Hotkey to toggle sharing
- [x] Client switching
- [x] Authentication
- [x] Auto-discovery (mDNS) - experimental
- [ ] Encryption (TLS)
- [ ] Alternative discovery methods (broadcast, manual server list)
- [ ] GUI interface
- [ ] Additional devices (MIDI, drawing tablets, etc.)
- [ ] Input filtering/mapping
- [ ] Named clients for easier identification
- [ ] Connection status indicators

## License

MIT
