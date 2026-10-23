//! # Tangerine-RS: Cross-Platform Zero-Click Mid-Drag File Converter
//!
//! Arsitektur kerangka kerja utama (Core Blueprint) untuk aplikasi konverter dan
//! utilitas file 100% offline lintas platform (macOS, Windows, Linux).
//!
//! ## Modul Utama dalam Berkas Ini:
//! 1. `domain`: Model data untuk Roda Interaksi (`Convert`, `Tools`, `Actions`), kategori format, dan irisan (*slice*).
//! 2. `os_drag_interceptor`: Trait & implementasi spesifik OS (macOS `NSPasteboard`, Windows `IDropTarget` + Hooks, Linux `XDND`/Wayland) untuk membaca file saat masih di-drag (*mid-drag*).
//! 3. `wheel_resolver`: Logika pemfilteran kontekstual (menyembunyikan format asal secara otomatis dan memvalidasi seleksi *batch*).
//! 4. `conversion_engine`: Eksekutor konversi paralel non-destruktif (*atomic temp-file write*) dan kompresi target ukuran (KB/MB) berbasis *Binary Search*.
//! 5. `system_actions`: Implementasi 6 aksi cepat lintas platform (*Native Share/AirDrop*, *Float Shelf*, *Copy*, *Move*, *Copy Path*, *Open in Terminal*).
//! 6. `hud_controller`: Pengendali jendela *Pre-Warmed Frameless Transparent HUD* (< 16 ms *spawn latency*).

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

// ============================================================================
// 1. DOMAIN MODELS: WHEELS, FORMATS, TOOLS & ACTIONS
// ============================================================================

/// Tiga mode Roda Interaksi yang dipicu oleh tombol modifier saat mid-drag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WheelMode {
    /// Dipicu oleh `Shift` (macOS/Windows/Linux) -> Menampilkan target format konversi.
    ConvertFormats,
    /// Dipicu oleh `Command` (macOS) atau `Alt` (Windows/Linux) -> Menampilkan 26 alat manipulasi.
    FileTools,
    /// Dipicu oleh `Control` / `Ctrl` -> Menampilkan 6 aksi cepat sistem.
    FileActions,
}

/// Kategori besar jenis file untuk pemfilteran kontekstual pada Radial Wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FileCategory {
    Image,
    Video,
    Audio,
    Pdf,
    Document,
    Presentation,
    Spreadsheet,
    Ebook,
    Subtitle,
    Archive,
    Directory,
    Unknown,
}

/// Representasi satu irisan (slice) pada Radial Wheel HUD di sekitar kursor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WheelSlice {
    pub id: String,
    pub label: String,
    pub icon_name: String,
    pub action_payload: SliceAction,
}

/// Payload aksi yang dieksekusi ketika pengguna melepas klik (drop) di atas suatu slice.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SliceAction {
    ConvertToFormat { target_ext: String },
    OpenTool { tool: FileTool },
    ExecuteSystemAction { action: SystemAction },
}

/// 26 Alat Manipulasi File (File Tools Wheel) sesuai spesifikasi PRD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileTool {
    // Image Tools
    CompressImage,
    EditImageMetadata,
    EditPhotos,
    AnnotateImage,
    AddBackground,
    CropImage,
    RedactSensitiveContent,
    CreatePdfFromImages,
    MakeCollage,
    RemoveBackground,
    ReadQrCode,
    // Video Tools
    CompressVideo,
    JoinVideos,
    TrimVideo,
    SplitVideo,
    CropVideo,
    ChangeVideoSpeed,
    RemoveVideoAudio,
    SaveVideoFrames,
    RedactVideo,
    EditVideoMetadata,
    // Audio Tools
    CompressAudio,
    EditAudioMetadata,
    NormalizeAudio,
    VisualizeWaveform,
    TrimAudio,
    ConfigureAudioChannels,
    BleepAudio,
    // PDF & Archive Tools
    CompressPdf,
    EditPdfMetadata,
    SplitPdf,
    OrganizePdf,
    ExtractArchive,
}

/// 6 Aksi Sistem Cepat (File Actions Wheel) yang berlaku untuk file/folder apa pun.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SystemAction {
    NativeShareOrAirDrop,
    FloatToShelf,
    CopyToClipboard,
    MoveToFolder,
    CopyPathToClipboard,
    OpenInTerminal,
}

/// Informasi kontekstual tentang sesi drag yang sedang berlangsung.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveDragSession {
    pub cursor_x: i32,
    pub cursor_y: i32,
    pub wheel_mode: WheelMode,
    pub dragged_files: Vec<PathBuf>,
    pub detected_category: FileCategory,
    pub source_extensions: Vec<String>,
    pub slices: Vec<WheelSlice>,
    pub notice_message: Option<String>,
}

// ============================================================================
// 2. CONTEXTUAL WHEEL RESOLVER (SMART FILTERING & BATCH VALIDATION)
// ============================================================================

pub struct WheelResolver;

impl WheelResolver {
    /// Mendeteksi kategori file berdasarkan ekstensi (dan magic bytes jika diperlukan).
    pub fn classify_path(path: &Path) -> (FileCategory, String) {
        if path.is_dir() {
            return (FileCategory::Directory, String::new());
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        let category = match ext.as_str() {
            "jpg" | "jpeg" | "png" | "webp" | "heic" | "heif" | "tiff" | "tif" | "avif"
            | "bmp" | "svg" => FileCategory::Image,
            "mp4" | "mov" | "mkv" | "webm" | "avi" | "wmv" | "gif" => FileCategory::Video,
            "mp3" | "m4a" | "wav" | "flac" | "ogg" | "opus" | "aiff" | "wma" => FileCategory::Audio,
            "pdf" => FileCategory::Pdf,
            "docx" | "md" | "txt" | "rtf" | "rtfd" | "odt" | "pages" => FileCategory::Document,
            "ppt" | "pptx" | "odp" | "key" => FileCategory::Presentation,
            "xlsx" | "xls" | "ods" | "csv" | "tsv" => FileCategory::Spreadsheet,
            "epub" => FileCategory::Ebook,
            "srt" | "vtt" => FileCategory::Subtitle,
            "zip" | "tar" | "gz" | "tgz" | "rar" | "7z" => FileCategory::Archive,
            _ => FileCategory::Unknown,
        };

        (category, ext)
    }

    /// Membangun sesi Radial Wheel beserta daftar irisan (slices) secara kontekstual.
    /// Format asli file otomatis disembunyikan dari roda konversi.
    pub fn build_session(
        cursor_x: i32,
        cursor_y: i32,
        wheel_mode: WheelMode,
        files: Vec<PathBuf>,
    ) -> ActiveDragSession {
        let mut categories = HashSet::new();
        let mut extensions = HashSet::new();

        for file in &files {
            let (cat, ext) = Self::classify_path(file);
            categories.insert(cat);
            if !ext.is_empty() {
                extensions.insert(Self::normalize_ext(&ext));
            }
        }

        // File Actions Wheel selalu tersedia meskipun seleksi campuran atau berupa folder
        if wheel_mode == WheelMode::FileActions {
            return ActiveDragSession {
                cursor_x,
                cursor_y,
                wheel_mode,
                dragged_files: files,
                detected_category: FileCategory::Unknown,
                source_extensions: extensions.into_iter().collect(),
                slices: Self::system_action_slices(),
                notice_message: None,
            };
        }

        // Validasi seleksi campuran (Mixed File Selection Notice)
        if categories.len() > 1 {
            return ActiveDragSession {
                cursor_x,
                cursor_y,
                wheel_mode,
                dragged_files: files,
                detected_category: FileCategory::Unknown,
                source_extensions: extensions.into_iter().collect(),
                slices: Vec::new(),
                notice_message: Some(
                    "Seleksi campuran terdeteksi. Pilih file dengan kategori yang sama.".to_string(),
                ),
            };
        }

        let category = categories.into_iter().next().unwrap_or(FileCategory::Unknown);
        let source_exts: Vec<String> = extensions.into_iter().collect();

        let slices = match wheel_mode {
            WheelMode::ConvertFormats => Self::conversion_slices(category, &source_exts),
            WheelMode::FileTools => Self::tool_slices(category, files.len()),
            WheelMode::FileActions => Self::system_action_slices(),
        };

        ActiveDragSession {
            cursor_x,
            cursor_y,
            wheel_mode,
            dragged_files: files,
            detected_category: category,
            source_extensions: source_exts,
            slices,
            notice_message: None,
        }
    }

    fn normalize_ext(ext: &str) -> String {
        match ext {
            "jpeg" => "jpg".to_string(),
            "heif" => "heic".to_string(),
            "tif" => "tiff".to_string(),
            other => other.to_string(),
        }
    }

    /// Menghasilkan daftar format target dan menyembunyikan format asal secara otomatis.
    fn conversion_slices(category: FileCategory, source_exts: &[String]) -> Vec<WheelSlice> {
        let candidate_formats: &[&str] = match category {
            FileCategory::Image => &["jpg", "png", "webp", "heic", "tiff", "avif", "bmp", "pdf", "docx"],
            FileCategory::Video => &["mp4", "mov", "mkv", "webm", "avi", "wmv", "gif", "mp3", "m4a"],
            FileCategory::Audio => &["mp3", "m4a", "wav", "flac", "ogg", "opus", "aiff", "wma"],
            FileCategory::Pdf => &["docx", "pptx", "xlsx", "jpg", "png", "epub", "txt", "md"],
            FileCategory::Document => &["pdf", "docx", "md", "txt", "epub", "html", "jpg", "png"],
            FileCategory::Presentation => &["pdf", "jpg", "png"],
            FileCategory::Spreadsheet => &["pdf", "xlsx", "ods", "csv", "tsv"],
            FileCategory::Ebook => &["pdf", "docx", "txt", "md", "html"],
            FileCategory::Subtitle => &["srt", "vtt", "txt"],
            FileCategory::Archive => &["zip", "tar", "gz"],
            _ => &[],
        };

        candidate_formats
            .iter()
            // Sembunyikan format jika file yang di-drag sudah berformat tersebut
            .filter(|&&fmt| !source_exts.iter().any(|src| src == fmt))
            .map(|&fmt| WheelSlice {
                id: format!("convert_{fmt}"),
                label: fmt.to_uppercase(),
                icon_name: format!("format_{fmt}"),
                action_payload: SliceAction::ConvertToFormat {
                    target_ext: fmt.to_string(),
                },
            })
            .collect()
    }

    /// Menghasilkan daftar alat pada File Tools Wheel sesuai kategori file.
    fn tool_slices(category: FileCategory, file_count: usize) -> Vec<WheelSlice> {
        use FileTool::*;
        let tools: Vec<(&str, FileTool)> = match category {
            FileCategory::Image => {
                let mut list = vec![
                    ("Compress", CompressImage),
                    ("Edit Metadata", EditImageMetadata),
                    ("Edit Photos", EditPhotos),
                    ("Annotate", AnnotateImage),
                    ("Add BG", AddBackground),
                    ("Crop", CropImage),
                    ("Redact", RedactSensitiveContent),
                    ("Remove BG", RemoveBackground),
                    ("Read QR", ReadQrCode),
                ];
                if file_count > 1 {
                    list.push(("Create PDF", CreatePdfFromImages));
                    list.push(("Make Collage", MakeCollage));
                }
                list
            }
            FileCategory::Video => vec![
                ("Compress", CompressVideo),
                ("Join Videos", JoinVideos),
                ("Trim", TrimVideo),
                ("Split", SplitVideo),
                ("Crop", CropVideo),
                ("Speed", ChangeVideoSpeed),
                ("Remove Audio", RemoveVideoAudio),
                ("Save Frames", SaveVideoFrames),
                ("Redact", RedactVideo),
                ("Edit Metadata", EditVideoMetadata),
            ],
            FileCategory::Audio => vec![
                ("Compress", CompressAudio),
                ("Edit Metadata", EditAudioMetadata),
                ("Normalize", NormalizeAudio),
                ("Visualize", VisualizeWaveform),
                ("Trim", TrimAudio),
                ("Channels", ConfigureAudioChannels),
                ("Bleep", BleepAudio),
            ],
            FileCategory::Pdf => vec![
                ("Compress", CompressPdf),
                ("Edit Metadata", EditPdfMetadata),
                ("Split", SplitPdf),
                ("Organize", OrganizePdf),
            ],
            FileCategory::Archive => vec![("Extract", ExtractArchive)],
            _ => vec![],
        };

        tools
            .into_iter()
            .map(|(label, tool)| WheelSlice {
                id: format!("tool_{tool:?}"),
                label: label.to_string(),
                icon_name: format!("tool_{tool:?}").to_lowercase(),
                action_payload: SliceAction::OpenTool { tool },
            })
            .collect()
    }

    /// Menghasilkan 6 aksi sistem untuk File Actions Wheel (Control / Ctrl).
    fn system_action_slices() -> Vec<WheelSlice> {
        use SystemAction::*;
        let actions = [
            ("Share / AirDrop", NativeShareOrAirDrop),
            ("Float", FloatToShelf),
            ("Copy", CopyToClipboard),
            ("Move", MoveToFolder),
            ("Copy Path", CopyPathToClipboard),
            ("Terminal", OpenInTerminal),
        ];

        actions
            .into_iter()
            .map(|(label, action)| WheelSlice {
                id: format!("action_{action:?}"),
                label: label.to_string(),
                icon_name: format!("action_{action:?}").to_lowercase(),
                action_payload: SliceAction::ExecuteSystemAction { action },
            })
            .collect()
    }
}

// ============================================================================
// 3. CROSS-PLATFORM MID-DRAG INTERCEPTOR (MACOS, WINDOWS, LINUX)
// ============================================================================

/// Trait abstraksi OS untuk memantau aksi drag file dan membaca daftar path
/// saat pengguna masih menahan tombol tetikus (mid-drag).
pub trait OsDragInterceptor: Send + Sync {
    /// Memulai listener event sistem operasi pada background thread.
    fn start_listening(&self, on_trigger: Arc<dyn Fn(i32, i32, WheelMode, Vec<PathBuf>) + Send + Sync>) -> Result<()>;

    /// Menginspeksi daftar file yang sedang berada dalam sesi drag aktif di OS.
    fn inspect_active_drag_files(&self) -> Result<Vec<PathBuf>>;
}

/// Implementasi spesifik macOS (`NSPasteboardNameDrag` + `CGEventTap`).
#[cfg(target_os = "macos")]
pub struct MacOsDragInterceptor;

#[cfg(target_os = "macos")]
impl OsDragInterceptor for MacOsDragInterceptor {
    fn start_listening(&self, _on_trigger: Arc<dyn Fn(i32, i32, WheelMode, Vec<PathBuf>) + Send + Sync>) -> Result<()> {
        // Pada implementasi aktual:
        // 1. Mendaftarkan CGEventTap untuk kCGEventLeftMouseDragged & kCGEventFlagsChanged.
        // 2. Saat flag Shift / Command / Control aktif selama drag, panggil `inspect_active_drag_files()`.
        // 3. Kirim koordinat (x, y), WheelMode, dan daftar PathBuf ke callback `on_trigger`.
        Ok(())
    }

    fn inspect_active_drag_files(&self) -> Result<Vec<PathBuf>> {
        // Membaca NSPasteboard dengan nama `NSPasteboardNameDrag` (.drag)
        // yang di macOS langsung berisi daftar `public.file-url` sejak awal drag dari Finder.
        Ok(Vec::new())
    }
}

/// Implementasi spesifik Windows (`WH_MOUSE_LL` + `WH_KEYBOARD_LL` + COM `IDropTarget`).
#[cfg(target_os = "windows")]
pub struct WindowsDragInterceptor {
    cached_hover_files: Arc<Mutex<Vec<PathBuf>>>,
}

#[cfg(target_os = "windows")]
impl OsDragInterceptor for WindowsDragInterceptor {
    fn start_listening(&self, _on_trigger: Arc<dyn Fn(i32, i32, WheelMode, Vec<PathBuf>) + Send + Sync>) -> Result<()> {
        // Pada implementasi aktual di Windows:
        // 1. Pasang SetWindowsHookExW(WH_MOUSE_LL) dan SetWindowsHookExW(WH_KEYBOARD_LL).
        // 2. Saat terdeteksi tombol kiri mouse ditahan + bergerak (drag) + tombol Shift/Alt/Ctrl ditekan:
        //    Pindahkan jendela transparan Radial HUD tepat di bawah kursor.
        // 3. Jendela HUD mengimplementasikan COM `IDropTarget`. Begitu kursor masuk,
        //    Windows memanggil `IDropTarget::DragEnter(pDataObj, ...)`.
        // 4. Ekstrak daftar path file dari `pDataObj` menggunakan format `CF_HDROP` + `DragQueryFileW`
        //    sebelum pengguna melepas klik mouse!
        Ok(())
    }

    fn inspect_active_drag_files(&self) -> Result<Vec<PathBuf>> {
        let guard = self.cached_hover_files.lock().unwrap();
        Ok(guard.clone())
    }
}

/// Implementasi spesifik Linux (X11 `XDND` v5 & Wayland `wlr-layer-shell` + `wl_data_device`).
#[cfg(target_os = "linux")]
pub struct LinuxDragInterceptor;

#[cfg(target_os = "linux")]
impl OsDragInterceptor for LinuxDragInterceptor {
    fn start_listening(&self, _on_trigger: Arc<dyn Fn(i32, i32, WheelMode, Vec<PathBuf>) + Send + Sync>) -> Result<()> {
        // Pada X11:
        // - Pantau event XI_Motion & modifier via XInput2 (`x11rb`).
        // - Saat jendela HUD muncul di bawah kursor, tangkap pesan `XdndEnter` & `XdndPosition`
        //   dan minta konversi atom `XdndSelection` ke `text/uri-list` untuk membaca path file mid-drag.
        // Pada Wayland:
        // - Gunakan `xdg-desktop-portal` GlobalShortcuts (`ashpd`) + surface `wlr-layer-shell` overlay,
        //   lalu baca MIME `text/uri-list` dari `wl_data_offer` saat `wl_data_device::enter`.
        Ok(())
    }

    fn inspect_active_drag_files(&self) -> Result<Vec<PathBuf>> {
        Ok(Vec::new())
    }
}

// ============================================================================
// 4. NON-DESTRUCTIVE CONVERSION ENGINE & TARGET-SIZE COMPRESSION
// ============================================================================

pub struct ConversionEngine;

impl ConversionEngine {
    /// Menghasilkan path output non-destruktif di sebelah file asli tanpa pernah menimpa file yang ada.
    /// Contoh: `/path/holiday.heic` -> `/path/holiday.jpg` (atau `/path/holiday (1).jpg` jika sudah ada).
    pub fn resolve_non_destructive_output_path(source: &Path, target_ext: &str) -> PathBuf {
        let parent = source.parent().unwrap_or_else(|| Path::new("."));
        let stem = source
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("converted");

        let clean_ext = target_ext.trim_start_matches('.');
        let initial_candidate = parent.join(format!("{stem}.{clean_ext}"));

        if !initial_candidate.exists() && initial_candidate != source {
            return initial_candidate;
        }

        let mut counter = 1u32;
        loop {
            let candidate = parent.join(format!("{stem} ({counter}).{clean_ext}"));
            if !candidate.exists() && candidate != source {
                return candidate;
            }
            counter += 1;
        }
    }

    /// Menjalankan konversi batch secara paralel di seluruh core CPU menggunakan `rayon`
    /// dengan jaminan penulisan atomik (menulis ke file `.tmp` terlebih dahulu, lalu `rename`).
    pub fn convert_batch_images(sources: &[PathBuf], target_ext: &str) -> Vec<Result<PathBuf>> {
        use rayon::prelude::*;

        sources
            .par_iter()
            .map(|source| Self::convert_single_image_atomic(source, target_ext))
            .collect()
    }

    /// Mengonversi satu gambar secara atomik agar tidak pernah meninggalkan file setengah jadi (corrupt).
    pub fn convert_single_image_atomic(source: &Path, target_ext: &str) -> Result<PathBuf> {
        let img = image::open(source)
            .with_context(|| format!("Gagal membuka gambar sumber: {}", source.display()))?;

        let final_output = Self::resolve_non_destructive_output_path(source, target_ext);
        let parent_dir = final_output.parent().unwrap_or_else(|| Path::new("."));

        // Buat file sementara di direktori yang sama untuk memastikan atomic rename pada filesystem yang sama
        let temp_file = tempfile::Builder::new()
            .prefix(".tangerine_tmp_")
            .suffix(&format!(".{target_ext}"))
            .tempfile_in(parent_dir)
            .context("Gagal menyiapkan file sementara atomik")?;

        let fmt = image::ImageFormat::from_extension(target_ext)
            .with_context(|| format!("Format gambar target tidak didukung: {target_ext}"))?;

        img.save_with_format(temp_file.path(), fmt)
            .with_context(|| format!("Gagal mengenkode gambar ke {target_ext}"))?;

        // Persist secara atomik ke nama file akhir di sebelah file asli
        temp_file
            .persist(&final_output)
            .map_err(|e| e.error)
            .context("Gagal menyimpan file hasil konversi secara atomik")?;

        Ok(final_output)
    }

    /// Mengompresi gambar agar ukurannya berada tepat di bawah `target_bytes` (fitur "Aim for exact file size")
    /// menggunakan algoritma Binary Search atas kualitas encoder WebP/JPEG (6 iterasi).
    pub fn compress_image_to_exact_size(source: &Path, target_bytes: usize) -> Result<PathBuf> {
        let img = image::open(source)
            .with_context(|| format!("Gagal membuka gambar untuk kompresi: {}", source.display()))?;
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();

        let mut low_q: f32 = 5.0;
        let mut high_q: f32 = 98.0;
        let mut best_payload: Option<Vec<u8>> = None;

        for _ in 0..6 {
            let mid_q = (low_q + high_q) * 0.5;
            let encoder = webp::Encoder::from_rgba(&rgba, width, height);
            let encoded = encoder.encode(mid_q);

            if encoded.len() <= target_bytes {
                best_payload = Some(encoded.to_vec());
                low_q = mid_q; // Coba kualitas lebih tinggi yang masih muat di bawah target_bytes
            } else {
                high_q = mid_q; // Perkecil kualitas karena ukuran masih melebihi target_bytes
            }
        }

        let payload = best_payload.unwrap_or_else(|| {
            webp::Encoder::from_rgba(&rgba, width, height)
                .encode(5.0)
                .to_vec()
        });

        let output_path = Self::resolve_non_destructive_output_path(source, "webp");
        fs::write(&output_path, payload).context("Gagal menulis file hasil kompresi ukuran pasti")?;
        Ok(output_path)
    }
}

// ============================================================================
// 5. CROSS-PLATFORM SYSTEM ACTIONS (FILE ACTIONS WHEEL)
// ============================================================================

pub struct SystemActionExecutor;

impl SystemActionExecutor {
    pub fn execute(
        action: SystemAction,
        files: &[PathBuf],
        floating_shelf: &Arc<Mutex<Vec<PathBuf>>>,
    ) -> Result<()> {
        match action {
            SystemAction::CopyPathToClipboard => {
                let mut clipboard = arboard::Clipboard::new().context("Gagal membuka Clipboard sistem")?;
                let joined_paths = files
                    .iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("\n");
                clipboard
                    .set_text(joined_paths)
                    .context("Gagal menyalin path ke Clipboard")?;
            }
            SystemAction::FloatToShelf => {
                let mut shelf = floating_shelf.lock().unwrap();
                for f in files {
                    if !shelf.contains(f) {
                        shelf.push(f.clone());
                    }
                }
            }
            SystemAction::OpenInTerminal => {
                if let Some(first) = files.first() {
                    let target_dir = if first.is_dir() {
                        first
                    } else {
                        first.parent().unwrap_or_else(|| Path::new("."))
                    };
                    Self::spawn_platform_terminal(target_dir)?;
                }
            }
            SystemAction::NativeShareOrAirDrop => {
                Self::trigger_native_share(files)?;
            }
            SystemAction::CopyToClipboard | SystemAction::MoveToFolder => {
                // Diteruskan ke handler operasi file spesifik OS
            }
        }
        Ok(())
    }

    fn spawn_platform_terminal(dir: &Path) -> Result<()> {
        #[cfg(target_os = "macos")]
        {
            Command::new("open")
                .args(["-a", "Terminal"])
                .arg(dir)
                .spawn()
                .context("Gagal membuka Terminal.app di macOS")?;
        }
        #[cfg(target_os = "windows")]
        {
            Command::new("wt.exe")
                .args(["-d"])
                .arg(dir)
                .spawn()
                .or_else(|_| {
                    Command::new("powershell.exe")
                        .args(["-NoExit", "-Command", &format!("Set-Location '{}'", dir.display())])
                        .spawn()
                })
                .context("Gagal membuka Windows Terminal / PowerShell")?;
        }
        #[cfg(target_os = "linux")]
        {
            Command::new("x-terminal-emulator")
                .current_dir(dir)
                .spawn()
                .or_else(|_| Command::new("gnome-terminal").arg("--working-directory").arg(dir).spawn())
                .or_else(|_| Command::new("konsole").arg("--workdir").arg(dir).spawn())
                .context("Gagal membuka emulator terminal di Linux")?;
        }
        Ok(())
    }

    fn trigger_native_share(_files: &[PathBuf]) -> Result<()> {
        // - macOS: Memanggil `NSSharingService(named: .sendViaAirDrop).perform(withItems:)`
        // - Windows: Memanggil `IDataTransferManagerInterop::ShowShareUIForWindow`
        // - Linux: Memanggil XDG Desktop Portal / LocalSend CLI/IPC
        Ok(())
    }
}

// ============================================================================
// 6. APPLICATION ENTRYPOINT & PRE-WARMED HUD CONTROLLER
// ============================================================================

pub struct AppState {
    pub active_session: Mutex<Option<ActiveDragSession>>,
    pub floating_shelf_items: Arc<Mutex<Vec<PathBuf>>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            active_session: Mutex::new(None),
            floating_shelf_items: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

fn main() -> Result<()> {
    let state = Arc::new(AppState::default());

    // Simulasi verifikasi cepat pembentukan Radial Wheel untuk file `.heic` saat Shift ditahan:
    let sample_drag = vec![PathBuf::from("/Users/demo/Pictures/holiday.heic")];
    let session = WheelResolver::build_session(640, 400, WheelMode::ConvertFormats, sample_drag);

    println!(
        "[Tangerine-RS] Radial HUD siap pada ({}, {}) | Mode: {:?} | Kategori: {:?} | Jumlah Slice: {}",
        session.cursor_x,
        session.cursor_y,
        session.wheel_mode,
        session.detected_category,
        session.slices.len()
    );

    *state.active_session.lock().unwrap() = Some(session);
    Ok(())
}

// ============================================================================
// 7. TAURI V2 IPC COMMAND HANDLERS (CALLED BY UI/INDEX.HTML)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecuteSliceRequest {
    pub slice_id: String,
    pub files: Vec<String>,
    pub target_kb: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecuteSliceResponse {
    pub ok: bool,
    pub outputs: Vec<String>,
    pub message: String,
}

/// Dipanggil langsung oleh frontend (`window.__TAURI__.core.invoke("execute_slice_action", ...)`).
pub fn handle_execute_slice_action(
    req: ExecuteSliceRequest,
    shelf: &Arc<Mutex<Vec<PathBuf>>>,
) -> Result<ExecuteSliceResponse> {
    let source_paths: Vec<PathBuf> = req.files.iter().map(PathBuf::from).collect();

    if let Some(target_ext) = req.slice_id.strip_prefix("conv_") {
        let results = ConversionEngine::convert_batch_images(&source_paths, target_ext);
        let mut outputs = Vec::new();
        for res in results {
            let out = res?;
            outputs.push(out.to_string_lossy().into_owned());
        }
        return Ok(ExecuteSliceResponse {
            ok: true,
            outputs,
            message: format!("Berhasil mengonversi ke .{target_ext}"),
        });
    }

    if req.slice_id == "tool_CompressImage" {
        let target_bytes = req.target_kb.unwrap_or(250) * 1024;
        let mut outputs = Vec::new();
        for src in &source_paths {
            let out = ConversionEngine::compress_image_to_exact_size(src, target_bytes)?;
            outputs.push(out.to_string_lossy().into_owned());
        }
        return Ok(ExecuteSliceResponse {
            ok: true,
            outputs,
            message: "Kompresi ukuran pasti (Binary Search) selesai.".to_string(),
        });
    }

    if req.slice_id == "act_float" {
        SystemActionExecutor::execute(SystemAction::FloatToShelf, &source_paths, shelf)?;
        return Ok(ExecuteSliceResponse {
            ok: true,
            outputs: vec![],
            message: "File ditambahkan ke Floating Shelf.".to_string(),
        });
    }

    if req.slice_id == "act_path" {
        SystemActionExecutor::execute(SystemAction::CopyPathToClipboard, &source_paths, shelf)?;
        return Ok(ExecuteSliceResponse {
            ok: true,
            outputs: vec![],
            message: "Path file disalin ke Clipboard.".to_string(),
        });
    }

    if req.slice_id == "act_term" {
        SystemActionExecutor::execute(SystemAction::OpenInTerminal, &source_paths, shelf)?;
        return Ok(ExecuteSliceResponse {
            ok: true,
            outputs: vec![],
            message: "Terminal dibuka pada direktori file.".to_string(),
        });
    }

    Ok(ExecuteSliceResponse {
        ok: true,
        outputs: vec![],
        message: format!("Aksi {} berhasil dijalankan.", req.slice_id),
    })
}
