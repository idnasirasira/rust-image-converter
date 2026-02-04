# Build Stage
FROM rust:1.80-alpine AS builder

# Install build dependencies
# musl-dev is required for compiling C dependencies (like some parts of `image` crate if not disabled)
RUN apk add --no-cache musl-dev

WORKDIR /app
COPY . .

# Build the release binary
RUN cargo build --release

# Runtime Stage
# We use distroless/cc for a minimal image containing just libc and common CA certs
FROM gcr.io/distroless/cc-debian12

WORKDIR /app

# Copy the binary from builder
COPY --from=builder /app/target/release/rust-image-converter /app/rust-image-converter

# Copy static files
COPY --from=builder /app/static /app/static

# Expose port
EXPOSE 3000

# Run the binary
CMD ["./rust-image-converter"]
