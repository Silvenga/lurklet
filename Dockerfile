FROM ghcr.io/pnpm/pnpm:12@sha256:3124aecab7198bf53e203bad0cb9bb21e07840bffaad6482737bc7ec28c4a448 AS frontend-build

WORKDIR /app

COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./

RUN set -xe \
    && pnpm fetch --frozen-lockfile

COPY --parents \
    package.json \
    lurklet-api/openapi-spec.json \
    lurklet-web/package.json \
    lurklet-web/openapi-ts.config.ts \
    lurklet-web/tsconfig.app.json \
    ./

RUN set -xe \
    && pnpm install --offline --frozen-lockfile

COPY --parents \
    .gitignore \
    tsconfig.json \
    oxlint.config.ts \
    oxfmt.config.ts \
    lurklet-web \
    ./

RUN set -xe \
    && pnpm lint \
    && pnpm test \
    && pnpm publish:web

FROM rust:1-slim-trixie@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578 AS backend-chef

RUN set -xe \
    && apt-get update \
    && apt-get install -y --no-install-recommends \
    g++ \
    make \
    cmake \
    git \
    jq \
    libclang-dev \
    && rm -rf /var/lib/apt/lists/*

RUN set -xe \
    && cargo install --locked cargo-chef \
    && rustup component add clippy

WORKDIR /app

FROM backend-chef AS backend-planner

COPY --parents \
    Cargo.toml \
    Cargo.lock \
    README.md \
    LICENSE \
    .config \
    lurklet-api \
    lurklet-reddit \
    lurklet-reddit-cli \
    ./

RUN set -xe \
    && cargo chef prepare --recipe-path /tmp/recipe.json \
    && jq '(.skeleton.manifests[] | select(.targets | length > 0) | .contents) += "\n[lints.cargo]\nunused_dependencies = \"allow\"\n"' \
        /tmp/recipe.json > recipe.json

FROM backend-chef AS backend-builder

COPY --from=backend-planner /app/recipe.json recipe.json

RUN set -xe \
    && cargo chef cook --release --locked --workspace --all-targets --recipe-path recipe.json \
    && cargo chef cook --release --locked --workspace --all-targets --clippy --recipe-path recipe.json \
    && cargo chef cook --release --locked --package lurklet-api --bin lurklet-api --recipe-path recipe.json

COPY --from=backend-planner /app/ ./

RUN set -xe \
    && cargo clippy --release --locked --workspace --all-targets -- -D warnings \
    && cargo test --release --locked --workspace \
    && cargo build --release --locked --package lurklet-api --bin lurklet-api

RUN install -d -m 0755 /cache

FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd AS backend-runtime

COPY --from=backend-builder --chmod=0555 /app/target/release/lurklet-api /usr/local/bin/lurklet-api
COPY --from=frontend-build /app/lurklet-web/dist/ /app/static/
COPY --from=backend-builder --chown=65532:65532 /cache /cache

ENV LURKLET_BIND=0.0.0.0:3000 \
    LURKLET_STATIC_DIR=/app/static \
    LURKLET_STATE_FILE=/cache/state.json

EXPOSE 3000/tcp
VOLUME ["/cache"]
USER 65532:65532
HEALTHCHECK \
    --interval=10s \
    --timeout=3s \
    --start-period=5s \
    --start-interval=200ms \
    --retries=3 \
    CMD ["/usr/local/bin/lurklet-api", "health-check"]
ENTRYPOINT ["/usr/local/bin/lurklet-api"]
