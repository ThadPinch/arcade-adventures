# syntax=docker/dockerfile:1
# Stage 1: compile the game to WebAssembly
FROM rust:1-slim AS build
RUN rustup target add wasm32-unknown-unknown
WORKDIR /app

# Build dependencies first so they cache between source-only changes
COPY Cargo.toml Cargo.lock ./
COPY .cargo ./.cargo
RUN mkdir -p src && echo 'fn main() {}' > src/main.rs \
 && cargo build --release --target wasm32-unknown-unknown \
 && rm -rf src

COPY src ./src
RUN touch src/main.rs && cargo build --release --target wasm32-unknown-unknown

# Stage 2: serve the static files with nginx
FROM nginx:1-alpine
COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY web/ /usr/share/nginx/html/
COPY --from=build /app/target/wasm32-unknown-unknown/release/arcade-adventures.wasm /usr/share/nginx/html/
EXPOSE 80
