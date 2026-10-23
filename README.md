# Tangerine-RS: Cross-Platform Zero-Click Offline File Converter

Aplikasi konverter dan utilitas file *zero-click mid-drag* 100% *offline* lintas platform (**macOS, Windows, dan Linux**) yang dibangun menggunakan **Rust** dan **Tauri v2**, terinspirasi dari [Tangerine for Mac](https://tangerineformac.com/).

## Struktur Proyek

```text
tangerine-rs/
├── README.md
├── ui/
│   └── index.html               # Komponen Frontend Radial Wheel HUD, Floating Shelf & Micro-Editor
└── src-tauri/
    ├── Cargo.toml               # Manifes dependensi Rust lintas platform
    ├── build.rs                 # Skrip build Tauri
    ├── tauri.conf.json          # Konfigurasi jendela HUD transparan & bundle lintas OS
    ├── capabilities/
    │   └── default.json         # Hak akses window & event lokal (0% izin jaringan keluar)
    └── src/
        └── main.rs              # Engine konversi atomik, Binary Search kompresi, & OS Drag Interceptor
```

## Cara Menjalankan & Mem-build Aplikasi

### 1. Prasyarat
- **Rust Toolchain** (`rustup` >= 1.80)
- **Tauri CLI v2**:
  ```bash
  cargo install tauri-cli --version "^2.0.0"
  ```
- **Dependensi Sistem (Khusus Linux):**
  ```bash
  sudo apt install libwebkit2gtk-4.1-dev build-essential libssl-dev libayatana-appindicator3-dev librsvg2-dev
  ```

### 2. Menjalankan Mode Pengembangan (Dev)
```bash
cd src-tauri
cargo tauri dev
```

### 3. Mem-build Installer Produksi Lintas Platform
```bash
cd src-tauri
cargo tauri build
```
- **macOS:** Menghasilkan `.dmg` dan `.app` di `target/release/bundle/dmg/`
- **Windows:** Menghasilkan `.msi` dan `.exe` (NSIS) di `target/release/bundle/msi/`
- **Linux:** Menghasilkan `.deb` dan `.AppImage` di `target/release/bundle/deb/`
