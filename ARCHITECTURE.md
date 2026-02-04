# System Architecture: All-in-One Image to WebP Converter

## 1. System Overview
Sistem ini adalah layanan konversi gambar berkinerja tinggi yang dibangun dengan **Rust**. Sistem dirancang untuk memproses konversi gambar ke format WebP secara **in-memory** (tanpa penyimpanan disk sementara) untuk memaksimalkan kecepatan I/O dan menjaga privasi data. Layanan ini container-ready dan mendukung single maupun bulk upload.

## 2. Technology Stack

### Core Backend (Rust)
| Category | Crate/Library | Justification |
| :--- | :--- | :--- |
| **Web Framework** | `axum` | Framework ergonomis, modular, dan sangat cepat (dibangun di atas Hyper & Tokio). |
| **Async Runtime** | `tokio` | De facto standard untuk I/O-bound task (network handling). |
| **Image Processing** | `image` | Library standar Rust untuk decoding/encoding format gambar. |
| **Parallelism** | `rayon` | Digunakan untuk CPU-bound task (encoding gambar) agar tidak memblokir async runtime. |
| **Zip Support** | `zip` | Membuat archive .zip secara on-the-fly untuk bulk download. |
| **Multipart** | `axum::extract::Multipart` | Handling file uploads secara efisien. |
| **Serialization** | `serde` & `serde_json` | Parsing JSON request/response. |
| **Logging** | `tracing` & `tracing-subscriber` | Structured logging untuk debugging dan monitoring. |
| **Error Handling** | `thiserror` & `anyhow` | Manajemen error yang idiomatic dan bersih. |

### Frontend
- **HTML5/CSS3/Vanilla JS**: UI Sederhana, ringan, tanpa build step yang kompleks.
- **Drag & Drop API**: User experience modern untuk upload file.

### Deployment & Environment
- **Docker**: Multistage build untuk menghasilkan image binary yang kecil (< 50MB dengan `distroless` atau `alpine`).
- **Coolify/VPS**: Kompatibel dengan deployment management tool modern.

---

## 3. Architecture & Data Flow

Sistem menggunakan pendekatan **In-Memory Pipeline**. Gambar yang diupload tidak pernah ditulis ke disk server, melainkan diproses langsung di RAM dan di-stream kembali ke client.

### Diagram Alur Data

```mermaid
graph TD
    User([User])
    LB[Load Balancer / Nginx]
    Axum[Axum Web Server]
    
    subgraph "In-Memory Rust Backend"
        Handler[Route Handler]
        Decoder[Image Decoder]
        Resizer[Resize/Optimize (Optional)]
        Encoder[WebP Encoder]
        Zip[Zip Writer (Bulk Only)]
        Rayon{Rayon ThreadPool}
    end

    User -- "Upload (Multipart)" --> LB
    LB --> Axum
    Axum --> Handler
    
    Handler -- "Bytes" --> Decoder
    Decoder -- "DynamicImage" --> Rayon
    
    Rayon -- "CPU Intensive Task" --> Resizer
    Resizer --> Encoder
    
    Encoder -- "WebP Bytes" --> Handler
    
    Handler -- "Response (Single)" --> User
    Handler -- "Response (Zip Stream)" --> Zip
    Zip -- "Application/Zip" --> User
```

### Penjelasan Flow
1. **Upload**: User mengirim file via Multipart Form.
2. **Buffering**: Server menerima stream byte ke dalam buffer memori (dibatasi ukurannya untuk mencegah DoS).
3. **Decoding**: Byte didecode menjadi struct `DynamicImage`.
4. **Parallel Processing**:
   - Karena encoding gambar adalah CPU-bound, kita menggunakan `rayon` (via `spawn_blocking` atau custom thread pool) untuk memisahkan load ini dari Tokio async worker.
   - Ini mencegah server menjadi tidak responsif terhadap request baru saat sedang mengkonversi gambar.
5. **Encoding**: Gambar di-encode ulang ke format WebP dengan parameter kualitas yang ditentukan (default: 80-90 lossy).
6. **Response**: Hasil byte WebP dikirim balik langsung (untuk single) atau dimasukkan ke Zip writer (untuk bulk).

---

## 4. API Design

### 1. Health Check
*   **GET** `/health`
*   **Response**: `200 OK` (Untuk uptime monitoring)

### 2. Single Image Conversion
*   **POST** `/api/convert/single`
*   **Content-Type**: `multipart/form-data`
*   **Body**: `file` (Binary image)
*   **Query Params**: `quality` (optional, default 80), `lossless` (bool, default false)
*   **Response**:
    *   Success: `200 OK`, Header `Content-Type: image/webp`, Body: Binary WebP
    *   Error: `400 Bad Request` (Invalid format), `413 Payload Too Large`

### 3. Bulk Image Conversion
*   **POST** `/api/convert/bulk`
*   **Content-Type**: `multipart/form-data`
*   **Body**: Multiple `files`
*   **Response**:
    *   Success: `200 OK`, Header `Content-Type: application/zip`, Body: Binary Zip containing WebPs
    *   Error: `400 Bad Request`

---

## 5. Optimization Strategy

### A. Concurrency Management (The "Async-Blocking" Bridge)
Tantangan terbesar di Rust web server adalah mencampur **I/O bound** (menerima HTTP request) dengan **CPU bound** (encoding gambar).
*   **Masalah**: Jika kita melakukan encoding gambar langsung di dalam `async fn`, satu request berat bisa memblokir satu thread Tokio, membuat server laggy.
*   **Solusi**: Gunakan `tokio::task::spawn_blocking` yang membungkus operasi berat dan melemparkannya ke thread pool khusus (separate from async runtime). Untuk operasi batch yang masif, kita bisa menggunakan `rayon` di dalam blocking task tersebut untuk memproses array gambar secara paralel.

### B. Memory Efficiency
*   **Stream Processing**: Untuk bulk upload yang sangat besar, kita bisa men-stream input dan output. Namun, untuk menjaga kompleksitas kode tetap rendah di awal, buffering in-memory (dengan limit size misal 10MB per file) lebih mudah diimplementasikan.
*   **Pre-allocation**: Mengalokasikan vector buffer dengan kapasitas yang diketahui (`Vec::with_capacity`) untuk mengurangi re-allocation overhead.

### C. Build Optimization (`release` profile)
Konfigurasi `Cargo.toml` untuk produksi:
```toml
[profile.release]
lto = true        # Link Time Optimization: binary lebih cepat
codegen-units = 1 # Optimasi code generation maksimal (tradeoff: waktu compile lebih lama)
opt-level = 3     # Level optimasi tertinggi
strip = true      # Buang debug symbols untuk binary lebih kecil
```

---

## 6. Project Structure

```text
rust-image-converter/
├── Cargo.toml
├── Dockerfile
├── .dockerignore
├── src/
│   ├── main.rs           # Entry point & Server startup
│   ├── error.rs          # Custom Error types
│   ├── api/
│   │   ├── mod.rs
│   │   ├── handlers.rs   # Endpoint logic (single/bulk)
│   │   └── routes.rs     # Router configuration
│   ├── core/
│   │   ├── mod.rs
│   │   └── processor.rs  # Image processing logic (CPU bound)
│   └── utils/
│       └── archive.rs    # Zip utility helpers
├── static/               # Frontend files
│   ├── index.html
│   ├── style.css
│   └── script.js
└── tests/                # Integration tests
```
