# 🚀 High-Performance In-Memory Image to WebP Converter

A blazing fast, privacy-focused image converter built with **Rust**, **Axum**, and **Rayon**. Designed for high-concurrency environments, it processes images entirely in memory without writing to disk, preventing SSD wear and ensuring data privacy.

![Rust](https://img.shields.io/badge/built_with-Rust-dca282.svg?logo=rust)
![Axum](https://img.shields.io/badge/Web_Framework-Axum-blue)
![Docker](https://img.shields.io/badge/Deployment-Docker-2496ed?logo=docker)

## ✨ Key Features

- **⚡ Ultra Fast**: Zero-disk IO. All conversions happen in RAM.
- **🦀 Concurrency**: Uses `Rayon` for parallel bulk processing and `Tokio` for async I/O.
- **🛡️ Security Hardened**:
    - **Anti-DoS**: Strictly limits image dimensions (max 8192x8192) to prevent "Pixel Flood" attacks.
    - **Rate Limiting**: IP-based rate limiting (60 requests/minute with burst of 10) to prevent abuse.
    - **Concurrency Control**: Global semaphore limits concurrent CPU-heavy tasks to prevent server overload.
    - **Sanitization**: Filename sanitization to prevent path traversal.
    - **Body Size Limit**: Maximum upload size of 50MB per request.
- **🖼️ Quality Control**: Adjustable WebP compression quality (0-100%).
- **📦 Bulk Conversion**: Upload multiple images and get a ZIP archive back.
- **📱 Modern UI**: Simple Drag & Drop interface with Dark Mode support.

## 🛠️ Architecture

- **Backend**: Rust (Axum, Tokio, Image, WebP, Rayon, Zip).
- **Frontend**: Vanilla HTML/CSS/JS (Lightweight, No external dependencies).
- **Deployment**: Multi-stage Docker build (Alpine Linux based, < 20MB image size).

## ⚠️ Limitations

- **Memory Bound**: Since it runs entirely in RAM, uploading 1GB of images requires >1GB of server RAM. Not suitable for massive archives on low-end hardware.
- **Sync Processing**: Large batches block the HTTP request until completion.
- **Output Format**: Currently only supports conversion **to WebP**.

## 🗺️ Future Roadmap

- **Resize & Scale**: Add query parameters to resize images (e.g., `?width=1920`).
- **AVIF Support**: Add support for the even more efficient AVIF format.
- **Metadata Stripping**: Option to remove EXIF data (GPS, Camera info) for privacy.
- **Watermarking**: Ability to add text or image watermarks automatically.

## 🚀 Getting Started

### Prerequisites

- [Rust & Cargo](https://rustup.rs/)
- [Docker](https://www.docker.com/) (Optional)

### Running Locally

1.  **Clone the repository**

    ```bash
    git clone https://github.com/yourusername/rust-image-converter.git
    cd rust-image-converter
    ```

2.  **Run the server**

    ```bash
    # Run in release mode for maximum performance
    cargo run --release
    ```

3.  **Open in Browser**
    Visit `http://localhost:3000`

## 🐳 Docker Deployment

1.  **Build the Image**

    ```bash
    docker build -t image-converter .
    ```

2.  **Run Container**
    ```bash
    docker run -p 3000:3000 --cpus="2" --memory="1g" image-converter
    ```

## 🔌 API Reference

### 1. Single Image Conversion

- **Endpoint**: `POST /api/convert/single?quality=80`
- **Body**: `Multipart/form-data` with key `file`.
- **Response**: `image/webp` file.

### 2. Bulk Image Conversion

- **Endpoint**: `POST /api/convert/bulk?quality=80`
- **Body**: `Multipart/form-data` with key `files` (multiple files).
- **Response**: `application/zip` archive containing WebP images.

## 🧠 Performance Notes

- **Memory Usage**: The server allocates memory dynamically. For bulk processing 50+ large images, ensure you have at least 1-2GB RAM available.
- **CPU Usage**: By default, it utilizes all available CPU cores for batch processing. You can limit this by setting the `cpus` flag in Docker.

## 📜 License

MIT
