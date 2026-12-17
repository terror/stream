FROM node:24-alpine AS client

WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build -- --mode=production

FROM rust:1-slim-trixie AS server

WORKDIR /usr/src/app
COPY . .
RUN cargo build --release

FROM debian:trixie-slim

RUN apt-get update \
  && apt-get install -y --no-install-recommends ca-certificates \
  && rm -rf /var/lib/apt/lists/*

COPY --from=client /app/client/dist assets
COPY --from=server /usr/src/app/target/release/stream /usr/local/bin

CMD ["stream", "serve", "--assets", "assets"]
