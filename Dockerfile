FROM rust:bookworm

RUN apt-get update && apt install -y protobuf-compiler
