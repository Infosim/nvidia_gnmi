FROM rust:bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends protobuf-compiler libprotobuf-dev && rm -rf /var/lib/apt/lists/*

WORKDIR /build

# Cache dependency compilation separately from source changes
COPY Cargo.toml Cargo.lock ./
COPY yang_macros/Cargo.toml yang_macros/
COPY yang_model/Cargo.toml yang_model/
COPY gnmi_server/Cargo.toml gnmi_server/

RUN mkdir -p yang_macros/src yang_model/src gnmi_server/src \
    && echo 'fn main() {}' > gnmi_server/src/main.rs \
    && touch yang_macros/src/lib.rs yang_model/src/lib.rs \
    && cargo build --release \
    && rm -rf yang_macros/src yang_model/src gnmi_server/src

COPY . .

RUN touch yang_macros/src/lib.rs yang_model/src/lib.rs gnmi_server/src/main.rs \
    && cargo build --release

FROM debian:bookworm-slim

COPY --from=builder /build/target/release/nvidia_gnmi_server /usr/local/bin/nvidia_gnmi_server

EXPOSE 57400

ENTRYPOINT ["nvidia_gnmi_server"]
