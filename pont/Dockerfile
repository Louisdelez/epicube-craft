# Image du pont d'Epicube Craft. A construire depuis la racine du depot :
#   docker build --platform linux/amd64 -f pont/Dockerfile -t epicube-craft-pont:AAAAMMJJ .
FROM rust:1.98-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p pont && cp target/release/epicube-craft-pont /epicube-craft-pont

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
COPY --from=build /epicube-craft-pont /usr/local/bin/epicube-craft-pont
ENV PONT_ADRESSE=0.0.0.0:8090
EXPOSE 8090
USER 10001:10001
CMD ["epicube-craft-pont"]
