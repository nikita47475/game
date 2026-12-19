# Capybara Universe - 47475

WebView client for https://clicker.company47475.com/ on Android, Windows, Linux and macOS.

- Uses the existing website accounts and login flow; it does not create a second account system.
- App UI marker: ?capybara_app=1. The website integration is in integrations/clicker-app-marker.js.
- Match deep link: capybara-universe://match/<MATCH_ID>.
- QR handoff helper: integrations/qr-match-open.js. It offers app or browser and falls back to HTTPS if the app cannot be opened.
- Android minimum is API 24 (Android 7.0).
- Windows target: Windows 10 and newer, with WebView2 runtime.
- macOS target: macOS 10.15 and newer.
- Linux build baseline: Ubuntu 22.04 / WebKitGTK 4.1; older distributions need individual compatibility tests.

The WebView version depends on each operating system's WebView provider and its update state. No app can guarantee future operating systems or every historical Linux distribution.

For verified HTTPS App Links / Universal Links, Android requires a real release signing certificate fingerprint in .well-known/assetlinks.json; Apple requires the Apple Team ID in apple-app-site-association. Templates are in integrations/. The values are intentionally placeholders until signing identities are available.

GitHub Actions creates platform artifacts. APK release signing is not configured; do not put keystore files or passwords in this repository.
