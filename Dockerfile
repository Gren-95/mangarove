# ---- CSS: the Tailwind standalone CLI, no Node
FROM debian:trixie-slim AS css
ARG TAILWIND_VERSION=4.3.5
ARG TAILWIND_SHA256=e47695cee3f0d90623a91f3939b08bdee610eb5ad99340adff9d4145b284d6cc
RUN apt-get update && apt-get install -y --no-install-recommends curl ca-certificates \
 && curl -fsSLo /usr/local/bin/tailwindcss "https://github.com/tailwindlabs/tailwindcss/releases/download/v${TAILWIND_VERSION}/tailwindcss-linux-x64" \
 && echo "${TAILWIND_SHA256}  /usr/local/bin/tailwindcss" | sha256sum -c - && chmod +x /usr/local/bin/tailwindcss
WORKDIR /build
COPY src/ src/
COPY web/ web/
RUN tailwindcss -i web/tailwind.css -o web/app.css --minify

# ---- server
FROM rust:1-slim-trixie AS build
ENV CARGO_BUILD_JOBS=4
# The image that ships is built for release with the unit tests run first. tests/run.sh asks for
# "quick" (no link-time optimisation: nearly as fast, built in a fraction of the time) and leaves
# the unit tests out, which run on their own anyway.
ARG PROFILE=release
ARG UNIT_TESTS=1
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
COPY assets/ assets/
COPY locales/ locales/
COPY --from=css /build/web/ web/
# The crates and what was built are kept between builds, so only what changed is built again.
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/build/target,sharing=locked \
    touch src/main.rs \
 && if [ "$UNIT_TESTS" = 1 ]; then cargo test --locked; fi \
 && cargo build --locked --profile "$PROFILE" \
 && cp "target/$PROFILE/mangarove" /mangarove

FROM debian:trixie-slim
# Security fixes released since the base image was made, then the certificates for HTTPS.
RUN apt-get update && apt-get upgrade -y && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
RUN useradd -u 3000 -U -M app && install -d -o app -g app /data /run/mangarove
COPY --from=build /mangarove /usr/local/bin/mangarove
USER app
# Decoding images would otherwise keep far more memory than it uses: fewer pools, and large
# buffers go back to the system right away.
ENV LISTEN=unix:/run/mangarove/mangarove.sock DATA_DIR=/data MALLOC_ARENA_MAX=2 MALLOC_MMAP_THRESHOLD_=1048576
# Asks the server itself over its socket or port; Suwayomi being down does not make it unhealthy.
HEALTHCHECK --interval=30s --timeout=10s --start-period=10s --retries=3 CMD ["mangarove", "--health"]
CMD ["mangarove"]
