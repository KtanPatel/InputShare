# InputShare Usage Guide

## Quick Start

### Server (Machine with physical devices)

**Windows:**
```bash
inputshare.exe server
```

**Linux/macOS:**
```bash
sudo ./inputshare server
```

Output:
```
Starting InputShare Server on port 7878
Server listening on 192.168.1.100:7878
Clients can connect using: inputshare client -h 192.168.1.100
```

### Client (Machine receiving input)

**Manual connection (Recommended):**

**Windows:**
```bash
inputshare.exe client --host 192.168.1.100
```

**Linux/macOS:**
```bash
sudo ./inputshare client --host 192.168.1.100
```

Replace `192.168.1.100` with your server's IP address.

**Auto-discover (Experimental):**

**Windows:**
```bash
inputshare.exe client
```

**Linux/macOS:**
```bash
sudo ./inputshare client
```

**Note:** Auto-discovery uses mDNS which is often blocked by Windows Firewall. Manual connection with `--host` is more reliable.

---

## Advanced Usage

### Custom Port

**Server:**
```bash
inputshare server --port 8080
```

**Client:**
```bash
inputshare client --host 192.168.1.100 --port 8080
```

### Multiple Clients

Run the client command on multiple machines simultaneously. All will receive the same input from the server.

---

## Network Setup

### Find Server IP Address

**Windows:**
```bash
ipconfig
```
Look for "IPv4 Address" under your active network adapter.

**Linux:**
```bash
ip addr show
```
or
```bash
hostname -I
```

**macOS:**
```bash
ifconfig
```
Look for "inet" under your active interface (en0 for WiFi, en1 for Ethernet).

### Firewall Configuration

**Windows:**
```bash
# Allow incoming connections on port 7878
netsh advfirewall firewall add rule name="InputShare" dir=in action=allow protocol=TCP localport=7878
```

**Linux (ufw):**
```bash
sudo ufw allow 7878/tcp
```

**macOS:**
System Preferences → Security & Privacy → Firewall → Firewall Options → Add inputshare

---

## Supported Devices

✅ **Keyboard** - All keys including modifiers, function keys, arrows  
✅ **Mouse** - Movement, left/right/middle click, scroll wheel  
✅ **Gamepad** - Xbox, PlayStation, generic controllers (buttons & analog sticks)

---

## Performance Tips

1. **Use wired Ethernet** for best latency (1-3ms)
2. **WiFi** adds 10-30ms latency (still usable for most tasks)
3. **Close bandwidth-heavy applications** on both machines
4. **Ensure both machines are on same subnet** (192.168.1.x)

---

## Troubleshooting

### Auto-discovery not working
- Check firewall allows mDNS (UDP port 5353)
- Ensure both machines on same subnet
- Some corporate networks block mDNS
- Use manual connection with `--host` as fallback

### "Permission denied" errors
- **Windows:** Run as Administrator
- **Linux/macOS:** Use `sudo` or add user to input group

### Client can't connect
- Check firewall settings
- Verify server IP address
- Ensure both machines on same network
- Try pinging server: `ping 192.168.1.100`

### Input not working on client
- **Windows:** Run as Administrator
- **macOS:** Grant Accessibility & Input Monitoring permissions
- **Linux:** Run with sudo or configure input group

### High latency
- Switch to wired Ethernet
- Check network congestion
- Close other network applications

---

## Stopping the Application

Press `Ctrl+C` in the terminal running server or client.

---

## Security Note

⚠️ **This application has NO encryption or authentication.**  
Only use on trusted local networks. Do not expose to the internet.

Future versions will add TLS encryption and authentication.
