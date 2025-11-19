# Creating a Release

## Automatic Release (Recommended)

GitHub Actions will automatically build binaries for all platforms when you create a release tag.

### Steps:

1. **Commit and push your changes:**
   ```bash
   git add .
   git commit -m "Release v0.1.0"
   git push
   ```

2. **Create and push a version tag:**
   ```bash
   git tag v0.1.0
   git push origin v0.1.0
   ```

3. **GitHub Actions will automatically:**
   - Build binaries for Windows, Linux, macOS (Intel & ARM)
   - Create a GitHub Release
   - Upload all binaries to the release

4. **Download binaries from:**
   ```
   https://github.com/KtanPatel/InputShare/releases
   ```

## Manual Release

If you prefer to build locally:

### Windows:
```bash
build.bat
```
Binary: `target\release\inputshare.exe`

### Linux:
```bash
./build.sh
```
Binary: `target/release/inputshare`

### macOS:
```bash
./build.sh
```
Binary: `target/release/inputshare`

## Version Numbering

Follow semantic versioning (MAJOR.MINOR.PATCH):
- **MAJOR**: Breaking changes
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes

Examples:
- `v0.1.0` - Initial release
- `v0.2.0` - Added new device support
- `v0.2.1` - Fixed connection bug
- `v1.0.0` - Stable release with encryption

## Release Checklist

- [ ] Update version in `Cargo.toml`
- [ ] Update `CHANGELOG.md` (if exists)
- [ ] Test on all platforms
- [ ] Commit changes
- [ ] Create and push tag
- [ ] Verify GitHub Actions build succeeds
- [ ] Test downloaded binaries
- [ ] Update release notes on GitHub
