# Karteikarten (Rust-Fassung): mehrstufiger Bau, schlankes Laufzeit-Image ohne Quellcode.
#
# Kontext ist die Wurzel des Repos (siehe .dockerignore), weil die Systemseite den Changelog
# `CHANGELOG.md` ins Binary einbettet (KK-41, E11). Bau: `make docker-build`, beim Ausrollen
# `infrastruktur/scripts/deploy-lokal.sh` (reicht Toolchain, cargo-chef, Version und Token durch).
#
# Stufen: chef (Werkzeug) → planner (Rezept der Abhängigkeiten) → builder (Abhängigkeiten, dann
# Dienst) → laufzeit. Vorlagen (askama), Bootstrap, PWA-Dateien und das Schema stecken im Binary.
#
# Das Chassis liegt in einem privaten Repo und kommt per Cargo-Git. Das Token kommt als
# BuildKit-Secret `gh_token` (nie als ARG: ein ARG steht in `docker history`), gilt nur in den zwei
# RUN-Schritten, die Abhängigkeiten holen, und landet in keiner Schicht (die URL-Umschreibung steht
# nur in Umgebungsvariablen des Schritts, nicht in einer .gitconfig).
#
# Toolchain und cargo-chef kommen aus rust/rust-toolchain.toml und rust/werkzeuge.env (docker-bau.sh
# bzw. deploy-lokal.sh lesen sie). Bewusst ohne
# Standardwert: Ein Bau ohne das Makefile scheitert laut, statt mit einer zweiten Version zu laufen.
ARG RUST_TOOLCHAIN
ARG CARGO_CHEF_VERSION
FROM rust:${RUST_TOOLCHAIN}-slim-bookworm AS chef
ARG CARGO_CHEF_VERSION
RUN apt-get update \
    && apt-get install -y --no-install-recommends git ca-certificates \
    && rm -rf /var/lib/apt/lists/*
RUN cargo install cargo-chef --locked --version =${CARGO_CHEF_VERSION}
WORKDIR /bau/rust
# Cargo holt Git-Abhängigkeiten mit dem git-Programm, damit die Umschreibung unten greift.
ENV CARGO_NET_GIT_FETCH_WITH_CLI=true

FROM chef AS planner
COPY rust/ .
RUN cargo chef prepare --recipe-path rezept.json

FROM chef AS builder
COPY --from=planner /bau/rust/rezept.json rezept.json
RUN --mount=type=secret,id=gh_token,required=true \
    GIT_CONFIG_COUNT=1 \
    GIT_CONFIG_KEY_0="url.https://x-access-token:$(cat /run/secrets/gh_token)@github.com/.insteadOf" \
    GIT_CONFIG_VALUE_0="https://github.com/" \
    cargo chef cook --release --locked --recipe-path rezept.json -p karteikarten
COPY rust/ .
COPY CHANGELOG.md /bau/CHANGELOG.md
# Ohne Feature demo: Speicher-Adapter und Attrappen gehören nicht ins Image (arch.sh prüft das).
RUN --mount=type=secret,id=gh_token,required=true \
    GIT_CONFIG_COUNT=1 \
    GIT_CONFIG_KEY_0="url.https://x-access-token:$(cat /run/secrets/gh_token)@github.com/.insteadOf" \
    GIT_CONFIG_VALUE_0="https://github.com/" \
    cargo build --release --locked -p karteikarten \
    && cp target/release/karteikarten /karteikarten

FROM debian:bookworm-slim AS laufzeit
ARG VERSION=0.0.0
ARG GIT_SHA=""
ARG BUILD_TIMESTAMP=unbekannt
LABEL org.opencontainers.image.title="karteikarten" \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.revision="${GIT_SHA}" \
      org.opencontainers.image.created="${BUILD_TIMESTAMP}" \
      org.opencontainers.image.source="https://github.com/mabaumga/karteikarten"
# Nicht root (L2-rust-dod). Die Django-Fassung lief als root: Vor dem ersten Start auf dem
# bestehenden Volume müssen /app/data und die Datei dem Nutzer 10001 gehören
# (rust/docs/betrieb.md, Umschalt-Checkliste „Dateirechte“).
RUN useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin karteikarten \
    && mkdir -p /app/data \
    && chown 10001:10001 /app/data
COPY --from=builder /karteikarten /usr/local/bin/karteikarten
USER 10001
WORKDIR /app
# KK_DATENBANK_URL hat bewusst keinen Wert im Image: Fehlt sie, bricht der Start ab (Rauchtest).
ENV KK_ADRESSE=0.0.0.0:8000 \
    KK_SICHERUNG=/app/data/backup \
    KK_LOGDATEI=/app/data/logs/karteikarten.log \
    KK_GIT_SHA=${GIT_SHA} \
    KK_BUILD_TIMESTAMP=${BUILD_TIMESTAMP}
EXPOSE 8000
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD ["/usr/local/bin/karteikarten", "--health"]
ENTRYPOINT ["/usr/local/bin/karteikarten"]
