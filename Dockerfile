# Build stage
FROM rust:1.96.0-alpine3.23 AS builder

WORKDIR /usr/local/src/message

# Copy dependency definitions
COPY Cargo.toml Cargo.lock ./

# Copy source code
COPY src ./src

# Build the application in release mode
RUN cargo build --release

# Runtime stage
FROM alpine:3.23

WORKDIR /usr/local/bin

# Add a non-root user for security
RUN addgroup -S message
RUN adduser -S message -G message

# Copy the binary from the builder stage
COPY --from=builder --chown=message:message /usr/local/src/message/target/release/message /usr/local/bin/message

# Expose the server port
EXPOSE 3000

# Set environment variables
ENV RUST_LOG=info
ENV SERVER_HOST=0.0.0.0
ENV SERVER_PORT=3000

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD wget -qO- http://localhost:3000/ || exit 1

# Run the application
CMD ["/usr/local/bin/message"]
