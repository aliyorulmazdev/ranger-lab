FROM node:22-bookworm-slim AS frontend
WORKDIR /app/web
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web/ ./
RUN npm run build

FROM rust:1.94-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY data/ data/
COPY routes/ routes/
COPY src/ src/
RUN cargo build --locked --release -j 2

FROM debian:bookworm-slim
WORKDIR /app
RUN mkdir /var/lib/ranger && chown 10001:10001 /var/lib/ranger
COPY --from=builder /app/target/release/ranger-lab ./server
COPY --from=frontend /app/web/dist web/dist
ENV RANGER_BIND=0.0.0.0:4180 RANGER_DB=/var/lib/ranger/queue.sqlite
USER 10001:10001
EXPOSE 4180
CMD ["./server"]
