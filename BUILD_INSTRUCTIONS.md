# Build Instructions for All Platforms

## Windows (Current Machine)

```bash
build.bat
```

Binary: `target\release\inputshare.exe`

---

## Linux

1. **Copy entire `InputShare` folder to Linux machine**

2. **Make build script executable:**
   ```bash
   chmod +x build.sh
   ```

3. **Run build:**
   ```bash
   ./build.sh
   ```

4. **Binary location:** `target/release/inputshare`

5. **Run server:**
   ```bash
   sudo ./target/release/inputshare server
   ```

6. **Run client:**
   ```bash
   sudo ./target/release/inputshare client --host <server-ip>
   ```

### Linux Permissions (Optional - avoid sudo):
```bash
sudo usermod -a -G input $USER
# Logout and login again
```

---

## macOS

1. **Copy entire `InputShare` folder to Mac**

2. **Install Xcode Command Line Tools (if not installed):**
   ```bash
   xcode-select --install
   ```

3. **Make build script executable:**
   ```bash
   chmod +x build.sh
   ```

4. **Run build:**
   ```bash
   ./build.sh
   ```

5. **Binary location:** `target/release/inputshare`

6. **Grant permissions:**
   - System Preferences → Security & Privacy → Privacy
   - Enable "Accessibility" for Terminal/your app
   - Enable "Input Monitoring" for Terminal/your app

7. **Run server:**
   ```bash
   ./target/release/inputshare server
   ```

8. **Run client:**
   ```bash
   ./target/release/inputshare client --host <server-ip>
   ```

---

## Quick Transfer Methods

### Option 1: USB Drive
Copy entire `InputShare` folder to USB, then to target machine.

### Option 2: Network Transfer (SCP)
```bash
# From Windows (using WSL or Git Bash)
scp -r InputShare user@target-machine:~/

# On target machine
cd ~/InputShare
./build.sh
```

### Option 3: Git Repository
```bash
# On Windows
cd InputShare
git init
git add .
git commit -m "Initial commit"
git remote add origin <your-repo-url>
git push -u origin main

# On Linux/macOS
git clone <your-repo-url>
cd InputShare
./build.sh
```

---

## File Sizes (Approximate)

- Windows: ~8-12 MB
- Linux: ~8-12 MB  
- macOS: ~8-12 MB

Each binary is standalone with no dependencies.
