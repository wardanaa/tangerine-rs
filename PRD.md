# Product Requirements Document (PRD): Aplikasi Zero-Click Offline File Converter Lintas Platform (Rust)

**Status Dokumen:** Draft Final v1.0  
**Tanggal:** 22 Oktober 2026  
**Target Platform:** macOS (Apple Silicon & Intel), Windows (10/11 x64 & ARM64), Linux (X11 & Wayland)  
**Teknologi Inti:** Rust  
**Referensi Benchmark:** [Tangerine for Mac](https://tangerineformac.com/) ([Mac App Store](https://apps.apple.com/us/app/tangerine-file-converter/id6813034065?mt=12))

## 1. Ringkasan Eksekutif & Visi Produk

Konversi dan manipulasi file sehari-hari umumnya mengharuskan pengguna membuka aplikasi *desktop* berukuran besar atau mengunggah file ke situs web konverter daring yang lambat dan berisiko terhadap privasi data. [Tangerine for Mac](https://tangerineformac.com/) memperkenalkan paradigma baru berupa utilitas *zero-click offline file converter* yang bekerja langsung di tengah aksi *drag-and-drop* (*mid-drag*) menggunakan menu melingkar (*radial wheel HUD*). Namun, sebagaimana tercantum pada halaman [Mac App Store Tangerine](https://apps.apple.com/us/app/tangerine-file-converter/id6813034065?mt=12) dan ulasan [Digital Trends](https://www.digitaltrends.com/computing/tangerine-for-mac-makes-file-conversions-seamless-with-a-simple-drag-and-drop-gesture/), aplikasi tersebut hanya tersedia secara eksklusif untuk macOS 13+ dengan cip Apple Silicon.

Dokumen ini mendefinisikan spesifikasi produk dan arsitektur teknis untuk membangun aplikasi **Zero-Click Offline File Converter & Utility** menggunakan bahasa pemrograman **Rust** yang berjalan secara *native* dan lintas platform di **macOS, Windows, dan Linux**. Aplikasi ini mengadopsi seluruh keunggulan antarmuka dan fungsionalitas [Tangerine for Mac](https://tangerineformac.com/)—mencakup tiga roda aksi kontekstual, rak file mengambang (*floating shelf*), ratusan opsi konversi format, serta puluhan alat penyuntingan media—dengan jejak memori minimal, akselerasi perangkat keras lokal, dan jaminan privasi 100% *offline*.

## 2. Hasil Studi Tampilan (UI/UX) & Fungsi Aplikasi Referensi

Berdasarkan analisis menyeluruh terhadap situs resmi [Tangerine for Mac](https://tangerineformac.com/), daftar [Mac App Store](https://apps.apple.com/us/app/tangerine-file-converter/id6813034065?mt=12), serta liputan [Digital Trends](https://www.digitaltrends.com/computing/tangerine-for-mac-makes-file-conversions-seamless-with-a-simple-drag-and-drop-gesture/), berikut adalah dekonstruksi tampilan visual dan mekanisme fungsional yang menjadi acuan desain produk:

### 2.1. Paradigma Interaksi "Zero-Click Mid-Drag"
* **Tanpa Jendela Utama Konvensional:** Aplikasi berjalan secara senyap di latar belakang sebagai ikon *Menu Bar* (macOS) atau *System Tray* (Windows/Linux).
* **Pemicu Berbasis Gestur Drag + Tombol Modifier:** Pengguna cukup menyeret (*drag*) satu atau beberapa file dari pengelola file bawaan OS (Finder, Windows Explorer, atau Nautilus/Dolphin/Thunar) lalu menahan tombol *modifier* pada papan ketik.
* **Eksekusi Saat Pelepasan File (Drop-to-Execute):** Begitu tombol *modifier* ditahan saat menyeret file, menu melingkar (*Radial Wheel*) muncul tepat di bawah kursor. Pengguna mengarahkan kursor ke irisan (*slice*) format atau alat yang diinginkan lalu melepas klik tetikus (*drop*).
* **Penyimpanan Non-Destruktif di Tempat Asal:** File hasil konversi langsung disimpan di folder yang sama tepat di sebelah file asli dengan ekstensi baru tanpa menimpa atau memindahkan file sumber.

### 2.2. Anatomi Tampilan Visual & Komponen UI
* **Radial Menu / Wheel HUD:**
  * Berupa *overlay* melingkar terbagi menjadi beberapa irisan (*multi-slice circular HUD*) yang muncul secara mulus (*spring/fade animation*) tepat berpusat pada posisi kursor.
  * Bagian lingkaran tengah menampilkan indikator jenis file input atau nama mode roda yang sedang aktif.
  * Setiap irisan menampilkan label format atau ikon alat dengan tipografi minimalis yang bersih. Saat kursor diarahkan ke salah satu irisan, irisan tersebut menyala dengan warna aksen oranye kontras tinggi (*tangerine highlight*).
  * **Pemfilteran Kontekstual Pintar:** Roda hanya menampilkan opsi yang valid untuk file yang sedang diseret. Format asli dari file tersebut otomatis disembunyikan dari roda konversi (misalnya, menyeret file `.png` tidak akan memunculkan opsi konversi ke `PNG`). Jika pengguna menyeret beberapa file dengan jenis yang sama (*batch*), roda menerapkan pilihan ke seluruh file sekaligus; jika jenis file campuran tidak kompatibel, roda menampilkan pemberitahuan kontekstual.
* **Tiga Roda Interaksi (Three Action Wheels):**
  * **Convert Formats Wheel (`Shift` / `⇧`):** Menampilkan target format konversi untuk file yang diseret (mencakup 275 kombinasi konversi di [Tangerine for Mac](https://tangerineformac.com/)).
  * **File Tools Wheel (`Command` / `⌘` atau `Option + Shift`):** Menampilkan 26 alat manipulasi dan penyuntingan spesifik sesuai kategori file (seperti kompresi, potong video, hapus metadata, sensor wajah/teks, atau penggabungan PDF).
  * **File Actions Wheel (`Control` / `⌃`):** Menampilkan 6 aksi cepat tingkat sistem untuk file atau folder apa pun (*AirDrop/Share*, *Float*, *Copy*, *Move*, *Copy Path*, *Open in Terminal*).
* **Floating Shelf Window ("Float"):**
  * Jendela mengambang kecil yang disematkan di tepi layar (*edge-pinned floating shelf*) tempat pengguna dapat menaruh file sementara (*stash*) untuk diseret kembali ke aplikasi atau folder lain dengan mudah.
* **Micro-Editor & Progress Popover Windows:**
  * Untuk aksi konversi langsung, hanya muncul jendela *popover* progres minimalis dengan bilah kemajuan (*progress bar*) dan tombol pintas untuk membuka lokasi file hasil di File Manager.
  * Untuk alat dari *File Tools Wheel* yang memerlukan parameter interaktif (seperti memilih rasio *crop*, menentukan target ukuran KB/MB kompresi, atau menggeser *timeline trim* video), muncul panel *micro-editor* mengambang yang ringan dan fokus pada satu tugas tersebut.

## 3. Kebutuhan Fungsional & Matriks Fitur Lintas Platform

Produk yang dibangun dengan Rust ini harus mendukung keseluruhan kapabilitas yang ada pada [Tangerine for Mac](https://tangerineformac.com/) dan mengadaptasinya agar berjalan seragam di macOS, Windows, dan Linux.

### 3.1. Pemetaan Pintasan Papan Ketik (Modifier Keys) Lintas Platform

Semua pintasan harus dapat dikustomisasi di menu *Settings*, dengan konfigurasi bawaan (*default*) sebagai berikut:

| Nama Roda (Wheel) | Pintasan Default macOS | Pintasan Default Windows & Linux | Fungsi Utama |
| :--- | :--- | :--- | :--- |
| **Convert Formats Wheel** | Tahan `Shift (⇧)` saat *drag* | Tahan `Shift` saat *drag* | Mengonversi file langsung ke format lain di direktori yang sama. |
| **File Tools Wheel** | Tahan `Command (⌘)` atau `⌥ + ⇧` saat *drag* | Tahan `Alt` (atau `Alt + Shift`) saat *drag* | Membuka alat pemrosesan/penyuntingan spesifik jenis file. |
| **File Actions Wheel** | Tahan `Control (⌃)` saat *drag* | Tahan `Ctrl` saat *drag* | Menjalankan utilitas sistem cepat pada file atau direktori. |

### 3.2. Matriks Dukungan Format Konversi (Convert Formats Wheel)

Sistem harus mendeteksi ekstensi serta *magic bytes* (MIME type) file dan menyediakan matriks konversi berikut:

| Kategori File | Format Input yang Didukung | Format Output yang Didukung | Catatan Fungsional |
| :--- | :--- | :--- | :--- |
| **Gambar (Images)** | JPG/JPEG, PNG, WebP, HEIC/HEIF, TIFF, AVIF, BMP, SVG, GIF | JPG, PNG, WebP, HEIC, TIFF, AVIF, BMP, PDF, DOCX | Menyembunyikan format asal secara otomatis; mendukung konversi *batch* banyak gambar sekaligus. |
| **Video** | MP4, MOV, MKV, WebM, AVI, WMV, GIF | MP4, MOV, MKV, WebM, AVI, WMV, GIF, MP3, M4A | Mendukung ekstraksi jalur audio langsung ke MP3/M4A dan konversi klip video ke animasi GIF. |
| **Audio** | MP3, M4A, WAV, FLAC, OGG, Opus, AIFF, WMA | MP3, M4A, WAV, FLAC, OGG, Opus, AIFF, WMA | Mempertahankan *tag* metadata dasar (ID3/Vorbis comments) saat transkoding. |
| **PDF** | PDF | DOCX, PPTX, XLSX, JPG, PNG, EPUB, TXT, Markdown (MD) | Konversi PDF ke JPG/PNG mengekstrak seluruh halaman sebagai gambar beresolusi tinggi (300 DPI). |
| **Dokumen & Teks** | DOCX, Markdown (MD), TXT, RTF, RTFD, ODT, Pages | PDF, DOCX, Markdown (MD), TXT, EPUB, HTML, JPG, PNG | Mendukung konversi dokumen teks ke format buku digital maupun tangkapan halaman gambar. |
| **Presentasi (Slides)** | PPT, PPTX, ODP, Keynote | PDF, JPG, PNG | Merender setiap *slide* menjadi halaman PDF atau rangkaian gambar berurutan. |
| **Spreadsheet** | XLSX, XLS, ODS, CSV, TSV | PDF, XLSX, ODS, CSV, TSV | Mengonversi lembar kerja antarformat tabel atau mencetaknya ke dokumen PDF rapi. |
| **E-Book** | EPUB | PDF, DOCX, TXT, Markdown (MD), HTML | Mengekstrak struktur bab EPUB ke dokumen yang dapat disunting. |
| **Subtitle** | SRT, VTT | SRT, VTT, TXT | Mengonversi format stempel waktu subtitle atau membersihkan stempel waktu menjadi teks murni (`TXT`). |
| **Arsip (Archives)** | ZIP, TAR, GZIP (`.tar.gz`), RAR, 7Z | ZIP, TAR, GZIP (`.tar.gz`) | Mengemas ulang arsip atau mengompresi beberapa file/folder yang diseret menjadi satu arsip. |

### 3.3. Spesifikasi 26 Alat Manipulasi File (File Tools Wheel)

Ketika pengguna menahan tombol pemicu *File Tools Wheel*, aplikasi menampilkan alat kontekstual berdasarkan kategori file yang sedang diseret:

#### A. Kategori Gambar (9 Alat + Utilitas)
1. **Compress:** Mengurangi ukuran file gambar tunggal atau *batch* berdasarkan persentase, preset kualitas, atau **target ukuran file pasti (KB/MB)**, dengan opsi mengubah dimensi piksel sekaligus.
2. **Edit Metadata:** Menampilkan, mengubah, atau menghapus bersih (*strip*) data EXIF, koordinat lokasi GPS, model kamera, dan stempel waktu.
3. **Edit Photos:** Panel pratinjau langsung untuk mengatur pencahayaan (*exposure*), kontras, saturasi warna, ketajaman, dan efek filter dasar.
4. **Annotate:** Menambahkan tanda panah, bentuk geometris, teks keterangan, dan penomoran langkah (*numbered callouts*) di atas gambar.
5. **Add Background:** Menempatkan gambar atau tangkapan layar di atas latar warna solid, gradien, atau gambar latar dengan pengaturan *aspect ratio*, jarak tepi (*padding*), bayangan (*drop shadow*), dan kelengkungan sudut (*corner radius*).
6. **Crop:** Memotong gambar tunggal atau *batch* menggunakan rasio aspek standar (`1:1`, `16:9`, `4:3`, dll.) atau dimensi piksel presisi, disertai fungsi rotasi (`90°`) dan *flip*.
7. **Redact (Privasi & Sensor):** Mendeteksi wajah dan teks secara lokal di perangkat (*on-device detection*) maupun seleksi manual untuk menyamarkan informasi sensitif dengan efek buram (*blur*), pikselasi, atau blok warna solid.
8. **Create PDF:** Menggabungkan beberapa gambar yang diseret sekaligus menjadi satu dokumen PDF multi-halaman sesuai urutan seleksi.
9. **Make Collage:** Menyusun beberapa gambar ke dalam tata letak *grid*, baris, kolom, atau bingkai unggulan (*featured layout*) dengan pengaturan jarak antar-gambar (*spacing*) dan warna latar.
10. **Remove Background & Read QR Code:** Memisahkan objek utama dari latar belakang menjadi PNG transparan secara lokal, serta memindai dan menyalin isi kode QR dari gambar langsung ke *clipboard*.

#### B. Kategori Video (10 Alat)
1. **Compress:** Memperkecil ukuran file video menggunakan pengaturan *bitrate*/CRF atau target ukuran file (MB) tanpa menghapus file asli.
2. **Join Videos:** Menggabungkan beberapa klip video (MP4, MOV, MKV) menjadi satu file video utuh dengan antarmuka pengurutan klip.
3. **Trim:** Editor *timeline* visual dengan pegangan titik awal/akhir (*in/out handles*), pratinjau pemutaran, dan navigasi presisi per *frame*.
4. **Split:** Menambahkan satu atau beberapa titik potong pada *timeline* untuk memecah satu video menjadi beberapa file klip terpisah di folder tujuan.
5. **Crop:** Memotong area tampilan video menggunakan kotak seleksi interaktif atau rasio aspek preset (misalnya mengubah `16:9` ke `9:16` vertikal) sambil menjaga sinkronisasi audio.
6. **Speed:** Mengubah kecepatan pemutaran video (misalnya `0.5x` hingga `4x`) dengan koreksi nada audio (*pitch-corrected audio*).
7. **Remove Audio:** Membisukan dan menghapus jalur audio dari satu atau sekumpulan file video secara instan.
8. **Save Video Frames:** Menelusuri *frame* video untuk mengekspor tangkapan layar (*snapshot*) beresolusi penuh dalam format PNG.
9. **Redact Video:** Menyamarkan area sensitif pada *frame* video menggunakan *overlay* buram (*blur*) atau kotak warna solid.
10. **Edit Metadata:** Membaca, mengubah, atau membersihkan metadata dan atribut tersemat pada kontainer video.

#### C. Kategori Audio (7 Alat)
1. **Compress:** Mengurangi ukuran file audio dengan penyesuaian *bitrate* dan *sample rate*.
2. **Edit Metadata:** Menyunting *tag* judul lagu, artis, album, nomor trek, tahun, dan sampul album (*cover art*).
3. **Normalize:** Menyetarakan tingkat kekerasan suara (*loudness normalization* standar LUFS/Peak) pada satu atau beberapa trek audio.
4. **Visualize:** Menampilkan visualisasi gelombang suara (*waveform*) interaktif untuk inspeksi cepat.
5. **Trim:** Memotong bagian awal dan akhir klip audio secara presisi.
6. **Channels:** Mengatur konfigurasi saluran audio (konversi Stereo ke Mono, pemisahan saluran kiri/kanan).
7. **Bleep:** Membisukan atau menyensor segmen waktu tertentu pada rekaman audio menggunakan bunyi nada (*tone overlay* 1 kHz).

#### D. Kategori PDF & Arsip (5 Alat)
1. **Compress PDF:** Mengoptimalkan struktur internal dan resolusi gambar di dalam dokumen PDF untuk memperkecil ukuran file.
2. **Edit PDF Metadata:** Mengubah atribut judul dokumen, penulis (*author*), subjek, dan kata kunci PDF, atau menghapusnya.
3. **Split PDF:** Mengekstrak halaman tertentu atau rentang halaman menjadi file PDF terpisah.
4. **Organize PDF:** Menggabungkan (*merge*) beberapa file PDF, menyusun ulang urutan halaman secara visual, atau menghapus halaman tertentu.
5. **Extract Archive:** Mengekstrak isi arsip terkompresi (ZIP, TAR, GZIP, RAR, 7Z) langsung ke subfolder baru di lokasi yang sama.

### 3.4. Spesifikasi 6 Aksi Sistem (File Actions Wheel) Lintas Platform

Berbeda dengan konversi, aksi pada roda ini berlaku untuk semua jenis file maupun folder:

| Aksi pada Tangerine | Implementasi macOS | Implementasi Windows | Implementasi Linux |
| :--- | :--- | :--- | :--- |
| **1. AirDrop / Native Share** | Memanggil panel *native* `NSSharingService` (AirDrop). | Memanggil dialog *Windows Share UI* (`IDataTransferManagerInterop`). | Integrasi *XDG Desktop Portal Share* / pengiriman lokal via protokol terbuka (kompatibel LocalSend/KDE Connect). |
| **2. Float (Drop Shelf)** | Menaruh file di jendela *Floating Shelf* di tepi layar. | Menaruh file di jendela *Floating Shelf* di tepi layar. | Menaruh file di jendela *Floating Shelf* di tepi layar. |
| **3. Copy** | Menyalin objek file ke *Clipboard* sistem untuk ditempel di Finder. | Menyalin objek file (`CF_HDROP`) ke *Clipboard* untuk ditempel di Explorer. | Menyalin URI file (`x-special/gnome-copied-files` & `text/uri-list`) ke *Clipboard*. |
| **4. Move** | Membuka pemilih folder cepat untuk memindahkan file asli. | Membuka pemilih folder cepat untuk memindahkan file asli. | Membuka pemilih folder cepat untuk memindahkan file asli. |
| **5. Copy Path** | Menyalin *path* absolut/relatif POSIX ke *Clipboard*. | Menyalin *path* Windows (`C:\...` atau POSIX) ke *Clipboard*. | Menyalin *path* absolut POSIX ke *Clipboard*. |
| **6. Open in Terminal** | Membuka direktori file di `Terminal.app` / `iTerm2`. | Membuka direktori di `Windows Terminal` (`wt.exe`) / `PowerShell`. | Membuka direktori di emulator terminal *default* pengguna (`x-terminal-emulator` / `$TERMINAL`). |

## 4. Arsitektur Teknis Berbasis Rust (Cross-Platform)

Membangun aplikasi *mid-drag radial converter* lintas platform memerlukan penanganan spesifik pada tingkat sistem operasi (OS) karena setiap OS memiliki protokol *Drag-and-Drop* (DnD) dan manajemen jendela yang berbeda.

### 4.1. Arsitektur Deteksi Mid-Drag & Inspeksi File Lintas OS

Agar roda konversi dapat muncul **saat pengguna masih menahan klik tetikus (mid-drag)** dan langsung mengetahui format file yang sedang diseret **sebelum file dilepas**, aplikasi mengimplementasikan lapisan abstraksi OS (`trait OsDragInterceptor`) di Rust:

1. **Implementasi macOS:**
   * **Deteksi Input:** Menggunakan `CGEventTap` (melalui crate `core-graphics`) untuk mendeteksi peristiwa `kCGEventLeftMouseDragged` yang disertai status tombol *modifier* (`Shift`, `Command`, `Control`).
   * **Inspeksi File Mid-Drag:** Membaca `NSPasteboard` global khusus *drag* (`NSPasteboardNameDrag` / `.drag`) menggunakan crate `objc2` dan `objc2-app-kit`. Di macOS, `NSPasteboard` menyimpan daftar URL file (`public.file-url`) sejak awal *drag* dimulai di Finder, sehingga aplikasi dapat langsung mengetahui ekstensi file bahkan sebelum jendela Radial HUD muncul.
2. **Implementasi Windows (10/11):**
   * **Deteksi Input:** Memasang *Low-Level Hooks* (`WH_MOUSE_LL` dan `WH_KEYBOARD_LL` melalui crate `windows`) untuk mendeteksi pola gerakan *drag* tetikus bersamaan dengan penekanan tombol `Shift`, `Alt`, atau `Ctrl`.
   * **Inspeksi File Mid-Drag (OLE `IDropTarget`):** Di Windows, daftar file yang sedang diseret tidak disimpan di *Clipboard* global, melainkan di dalam objek COM `IDataObject` milik sesi OLE Drag-and-Drop. Begitu *hook* mendeteksi *drag* + *modifier*, aplikasi segera memindahkan jendela transparan Radial HUD tepat di bawah kursor. Jendela ini mengimplementasikan antarmuka COM `IDropTarget`. Saat kursor menyentuh jendela tersebut, Windows memanggil metode `IDropTarget::DragEnter` dengan membawa pointer `IDataObject`. Aplikasi langsung membaca struktur `CF_HDROP` dari `IDataObject` pada tahap `DragEnter` (sebelum pengguna melepas klik!) dan merender irisan format yang sesuai dalam waktu kurang dari 5 milidetik.
3. **Implementasi Linux (X11 & Wayland):**
   * **X11:** Memantau input via ekstensi `XInput2` (`x11rb`) dan menerapkan protokol **XDND v5**. Ketika jendela Radial HUD diposisikan di bawah kursor, sumber *drag* mengirimkan pesan `XdndEnter` yang berisi daftar tipe data (`text/uri-list`). Aplikasi meminta konversi seleksi `XdndSelection` saat status masih *hover* (`XdndPosition`) untuk membaca *path* file sebelum `XdndDrop` terjadi.
   * **Wayland:** Karena protokol keamanan Wayland mengisolasi koordinat kursor global antar-jendela, aplikasi menggunakan protokol **`wlr-layer-shell`** (via `smithay-client-toolkit`) atau permukaan *overlay* yang diaktifkan melalui *shortcut* global (`xdg-desktop-portal` `GlobalShortcuts` via crate `ashpd`). Begitu permukaan *layer-shell* aktif di bawah kursor selama aksi *drag*, protokol `wl_data_device::enter` dan `wl_data_offer` langsung menyerahkan MIME type dan deskriptor file untuk merender roda aksi secara instan.

### 4.2. Kerangka Kerja Antarmuka (GUI Framework) di Rust

Untuk mencapai keseimbangan antara performa tinggi, ukuran biner yang ringkas, animasi vektor 60/120 FPS pada Radial Wheel, serta kemudahan membangun belasan jendela *micro-editor* (untuk *trim* video, *crop* gambar, dan penyusunan PDF):

* **Arsitektur Utama: Tauri v2 + Vello/Canvas2D Frontend (Svelte 5 / SolidJS Ultra-Light):**
  * **Windowing & System Tray:** Menggunakan `tauri` v2 (`tao` + `wry`) bersama `tray-icon` untuk manajemen ikon di *Menu Bar* / *System Tray*.
  * **Pre-Warmed HUD Window:** Jendela Radial HUD dibuat satu kali saat aplikasi mulai (*startup*) dalam kondisi tersembunyi (`visible: false`), tanpa dekorasi (`decorations: false`), transparan (`transparent: true`), selalu di paling atas (`always_on_top: true`), dan tidak tampil di *Taskbar/Dock* (`skip_taskbar: true`). Saat dipicu, jendela hanya diubah posisinya ke koordinat kursor dan ditampilkan (`show()`) sehingga waktu muat UI mencapai **< 10 ms** (tanpa jeda inisialisasi WebView).
  * **Alternatif Pure-Native (Opsi Tanpa WebView):** Menggunakan crate **Iced** atau **GPUI** dengan *renderer* GPU `wgpu` untuk menggambar geometri irisan *Radial Wheel* menggunakan *shader* WGSL secara langsung.

### 4.3. Stack Pustaka Pemrosesan File (Rust Crates & Engine Lokal)

Seluruh pemrosesan berjalan secara lokal menggunakan kombinasi *pure Rust crates* dan pustaka *native* yang ditautkan secara statis (*statically linked*) atau dibundel sebagai *sidecar*:

| Modul / Kategori | Crate / Pustaka Rust yang Digunakan | Fungsi Teknis |
| :--- | :--- | :--- |
| **Orkestrasi & Konkurensi** | `tokio`, `rayon`, `crossbeam-channel` | Manajemen antrean tugas asinkron, paralelisme multi-inti CPU untuk konversi *batch*, dan pembatalan tugas (*cancellation token*). |
| **Deteksi Tipe File** | `infer`, `mime_guess` | Mengenali format file berdasarkan *magic bytes* header biner dan ekstensi. |
| **Pemrosesan Gambar** | `image`, `fast_image_resize` (SIMD), `webp`, `ravif`, `libheif-rs`, `resvg` | Konversi format gambar berkecepatan tinggi dengan instruksi SIMD (AVX2 / NEON), perubahan ukuran, rotasi, dan *crop*. |
| **Kompresi Target Ukuran** | Algoritma *Binary Search* di atas encoder `mozjpeg-sys`, `oxipng`, `webp` | Mencari parameter kualitas (`q`) optimal secara paralel dalam 4–6 iterasi agar ukuran output tepat di bawah target KB/MB pengguna. |
| **Metadata Gambar & Audio** | `little_exif`, `kamadak-exif`, `lofty` | Membaca, menyunting, dan menghapus bersih (*strip*) tag EXIF/GPS pada foto serta tag ID3v2/Vorbis/MP4 pada audio/video. |
| **Deteksi Wajah/Teks & QR (On-Device)** | `ort` (ONNX Runtime Rust), `rqrr` / `rxing` | Menjalankan model *quantized* ringan (`UltraFace-RFB-320` < 1.5 MB & `PP-OCRv4` lokal) untuk fitur **Redact** wajah/teks tanpa internet, serta dekoder QR code. |
| **Pemrosesan Video & Audio** | `ffmpeg-next` (atau *bundled static FFmpeg/FFprobe*), `symphonia`, `hound` | Transkoding video/audio, *trim*, *split*, *join*, *crop*, *speed* (`atempo`), *loudness normalization* (`ebur128`), dan *bleep* dengan akselerasi GPU (`VideoToolbox`, `NVENC`, `VAAPI`, `MediaFoundation`). |
| **Manipulasi & Render PDF** | `lopdf`, `pdf-writer`, `pdfium-render`, `printpdf` | Menggabungkan (*merge*), memecah (*split*), menyusun ulang halaman, kompresi objek PDF, dan merender halaman PDF ke PNG/JPG 300 DPI. |
| **Dokumen, Tabel & E-Book** | `pulldown-cmark`, `docx-rs`, `calamine`, `rust_xlsxwriter`, `csv`, `epub` | Konversi dua arah antara Markdown, HTML, TXT, DOCX, pembacaan/penulisan XLSX/ODS/CSV, dan ekstraksi struktur EPUB. |
| **Manajemen Arsip** | `zip`, `tar`, `flate2`, `sevenz-rust`, `unrar` | Mengekstrak dan mengompresi arsip ZIP, TAR, GZIP, 7Z, serta RAR secara *streamed*. |
| **Integrasi Sistem & Clipboard** | `arboard`, `trash`, `notify`, `open` | Menyalin file/path ke *Clipboard* lintas OS, manajemen file, dan membuka aplikasi terminal/folder. |

## 5. Alur Kerja Pengguna (User Flows)

### 5.1. Alur 1: Konversi Instan Satu atau Banyak File (Zero-Click)
1. Pengguna memilih `holiday.heic` (atau 10 file `.heic` sekaligus) di pengelola file OS dan mulai menyeretnya (*drag*).
2. Sambil menahan klik tetikus, pengguna menekan tombol `Shift`.
3. Radial HUD muncul tepat di bawah kursor menampilkan opsi: `JPG`, `PNG`, `WebP`, `TIFF`, `AVIF`, `PDF`.
4. Pengguna menggeser kursor sedikit ke irisan `JPG` (irisan berubah warna menjadi oranye terang) lalu melepas klik tetikus (*drop*).
5. Radial HUD menutup dengan animasi cepat; jika proses memakan waktu > 300 ms, muncul *popover* progres kecil di sudut layar.
6. File `holiday.jpg` langsung tercipta di folder yang sama tepat di sebelah `holiday.heic`.

### 5.2. Alur 2: Penggunaan Alat Interaktif (Contoh: Compress ke Ukuran Pasti atau Redact)
1. Pengguna menyeret `dokumen_ktp.png` sambil menahan tombol `Command` (macOS) atau `Alt` (Windows/Linux).
2. *File Tools Wheel* muncul menampilkan: `Compress`, `Edit Metadata`, `Edit Photos`, `Annotate`, `Add Background`, `Crop`, `Redact`, `Create PDF`.
3. Pengguna melepas file pada irisan `Redact`.
4. Jendela *micro-editor* muncul menampilkan gambar tersebut; mesin ONNX lokal secara otomatis menandai kotak pembatas (*bounding box*) pada wajah dan teks nomor identitas.
5. Pengguna mengklik tombol **Apply Blur & Save** (atau memilih sensor tambahan secara manual).
6. File `dokumen_ktp_redacted.png` disimpan di sebelah file asli tanpa pernah terhubung ke internet.

### 5.3. Alur 3: Menyimpan File Sementara di Floating Shelf ("Float")
1. Pengguna menyeret file dari suatu subfolder yang dalam, menekan `Ctrl` (*File Actions Wheel*), lalu melepasnya pada irisan `Float`.
2. Jendela kecil **Floating Shelf** muncul menempel di tepi kanan/kiri layar berisi kartu pratinjau file tersebut.
3. Pengguna berpindah ke aplikasi lain (misalnya klien email, aplikasi pesan, atau folder tujuan lain) lalu menyeret file keluar dari *Floating Shelf* langsung ke aplikasi tujuan.

## 6. Kebutuhan Non-Fungsional (Non-Functional Requirements)

* **Privasi & Keamanan Mutlak (Zero-Trust Offline Architecture):**
  * Aplikasi **dilarang** melakukan koneksi jaringan keluar untuk pemrosesan file apa pun. Seluruh konversi, pengenalan teks/wajah untuk redaksi, dan pembacaan metadata berjalan 100% di perangkat pengguna.
  * Pada macOS dan Linux (Flatpak/Snap), manifes izin aplikasi harus menonaktifkan izin akses jaringan (`network` sandbox entitlement dicabut pada *worker process*).
* **Performa & Responsivitas Antarmuka:**
  * **Latensi Pemicu Roda (HUD Spawn Latency):** Maksimal **16 ms** sejak tombol *modifier* ditekan hingga *Radial Wheel* tampil di layar (setara 1 *frame* pada layar 60Hz), tanpa *highlight lag* meskipun aplikasi telah berada dalam status *idle* berjam-jam.
  * **Jejak Memori Latar Belakang (Idle Memory Footprint):** Maksimal **25–35 MB RAM** saat berjalan di *System Tray / Menu Bar* menunggu aksi *drag*.
  * **Penggunaan CPU Saat Idle:** **0.0%** ketika tidak ada operasi *drag* atau antrean konversi yang berjalan.
* **Keamanan File (Non-Destructive Guarantee):**
  * File sumber tidak boleh pernah ditimpa (*overwrite*) atau dihapus. Jika nama file output sudah ada di folder yang sama (misalnya `foto.jpg` sudah ada), sistem otomatis menambahkan sufiks inkremental (`foto (1).jpg` atau `foto_converted.jpg` sesuai preferensi pengguna).
  * Penulisan file output menggunakan mekanisme *atomic write* (menulis ke file `.tmp` terlebih dahulu, lalu melakukan *rename* setelah proses berhasil 100%) agar tidak meninggalkan file rusak (*corrupt*) jika pengguna membatalkan proses di tengah jalan.

## 7. Peta Jalan Pengembangan (Development Roadmap)

| Fase | Target Waktu | Cakupan Fitur Utama (Deliverables) |
| :--- | :--- | :--- |
| **Fase 1: Core Engine & Radial HUD (MVP)** | Minggu 1–4 | Implementasi `OsDragInterceptor` untuk macOS, Windows, dan Linux (X11); UI *Radial Wheel HUD* dengan 3 roda (*Convert*, *Tools*, *Actions*); konversi Gambar, Audio, Arsip, dan 6 *File Actions* sistem. |
| **Fase 2: Video, PDF & Floating Shelf** | Minggu 5–8 | Integrasi pipeline FFmpeg berakselerasi perangkat keras untuk konversi & *tools* Video/Audio (*Trim*, *Split*, *Join*, *Compress*, *Normalize*); modul PDF (*Merge*, *Split*, *Compress*, *PDF-to-Image*); fitur *Floating Shelf ("Float")* & dukungan Wayland penuh. |
| **Fase 3: On-Device AI Tools & Office Formats** | Minggu 9–12 | Fitur *Redact* otomatis (deteksi wajah & teks lokal via ONNX Runtime), penghapusan latar belakang gambar (*Remove BG*), konversi dokumen kompleks (DOCX, XLSX, PPTX, EPUB), penyempurnaan *installer* lintas platform (`.dmg`, `.msi`/`.exe`, `.deb`/`.AppImage`), dan pengujian beban (*stress testing*). |

## 8. Kriteria Keberhasilan (Success Metrics)

1. **Paritas Fitur Benchmark:** Mencapai 100% paritas interaksi dengan [Tangerine for Mac](https://tangerineformac.com/) pada ketiga roda (*Convert*, *Tools*, *Actions*) sekaligus membuka akses bagi pengguna Windows dan Linux.
2. **Kecepatan Alur Kerja:** Menyelesaikan konversi gambar atau dokumen standar dalam waktu **< 1,5 detik** sejak file dilepas (*drop*) pada irisan roda hingga file hasil muncul di folder yang sama.
3. **Stabilitas Lintas Platform:** Tingkat keberhasilan deteksi *mid-drag* dan pembacaan payload file mencapai **> 99,5%** pada Finder (macOS), File Explorer (Windows 10/11), serta Nautilus/Dolphin/Thunar (Linux).
