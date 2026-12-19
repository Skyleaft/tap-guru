---
name: tapguru-release
description: >-
  Release workflow for TapGuru Mobile APK: bump version in mobile/pubspec.yaml,
  build a release APK targeting android-arm and android-arm64 (auto-updater
  safe), commit/tag the version bump, and create a GitHub Release with the APK
  asset uploaded via gh CLI. Use this skill when the user asks to build a
  release APK, bump the mobile app version, or publish a GitHub release.
---

# TapGuru Mobile APK Release Workflow

Step-by-step workflow to bump `tapguru_mobile`, build a compact release APK
(`android-arm` + `android-arm64`, excluding `x86_64`), and publish it to GitHub
Releases so the in-app auto-updater (`mobile/lib/features/updater/updater_service.dart`)
picks it up safely.

## Prerequisites

- Run commands from the repository root (`e:\repo\rust\tap-guru`).
- Confirm `gh` CLI is authenticated (`gh auth status`).
- Confirm working tree is clean on `main` (or the intended release branch).
- Note: Do **not** use `--split-per-abi` unless `updater_service.dart` has been
  updated to select assets by device ABI; the current updater downloads the
  first `.apk` asset in the release.

## Steps

### 1. Determine & Bump Version in `mobile/pubspec.yaml`

1. Read the current `version:` line in `mobile/pubspec.yaml` (format:
   `MAJOR.MINOR.PATCH+BUILD`, e.g. `1.0.0+1`).
2. Bump according to the requested release type (default to **patch** if
   unspecified), and **always** increment `+BUILD` by 1:
   - Patch: `1.0.0+1` → `1.0.1+2`
   - Minor: `1.0.0+1` → `1.1.0+2`
   - Major: `1.0.0+1` → `2.0.0+2`
3. Update `mobile/pubspec.yaml` with the new version.
4. Let the new semver tag be `v<MAJOR>.<MINOR>.<PATCH>` (e.g. `v1.0.1`).

### 2. Commit Version Bump

1. Stage and commit `mobile/pubspec.yaml`:
   ```powershell
   git add mobile/pubspec.yaml
   git commit -m "chore(mobile): bump version to v<VERSION>"
   git push
   ```
   (Skip pushing directly to `main` if the user wants a PR for the bump first.)

### 3. Build Release APK (`arm` + `arm64` Only)

Run from `mobile/`:

```powershell
flutter build apk --release --target-platform=android-arm,android-arm64
```

Output file:
`mobile/build/app/outputs/flutter-apk/app-release.apk`

Optionally verify file size and copy/rename for a clear release asset name:

```powershell
Copy-Item mobile\build\app\outputs\flutter-apk\app-release.apk mobile\build\app\outputs\flutter-apk\tapguru-v<VERSION>.apk -Force
Get-Item mobile\build\app\outputs\flutter-apk\tapguru-v<VERSION>.apk | Select-Object Name, @{Name='SizeMB';Expression={[math]::Round($_.Length/1MB,2)}}
```

### 4. Create GitHub Release & Upload APK

Create a release with tag `v<VERSION>` (must match semver so
`UpdaterService.compareSemver` detects the update) and upload the single APK:

```powershell
gh release create v<VERSION> mobile\build\app\outputs\flutter-apk\tapguru-v<VERSION>.apk `
  --title "TapGuru v<VERSION>" `
  --notes "<ringkasan perubahan>" `
  --target main
```

### 5. Verify Release

- Confirm the release appears as **latest** and has the `.apk` asset attached:
  ```powershell
  gh release view v<VERSION> --json tagName,assets,url
  ```
- Report back to the user:
  - New version (`MAJOR.MINOR.PATCH+BUILD`)
  - APK size (MB) and target platforms (`android-arm`, `android-arm64`)
  - GitHub Release URL
  - Reminder: if the release requires a forced update, update
    `MIN_SUPPORTED_APP_VERSION` in backend `.env`/deployment config.
