#!/usr/bin/env bash
set -euo pipefail

REGISTRY="harbor.infosim.net/research"
IMAGE="gpu_gnmi_server"
VERSION=$(grep -m1 '^version' gnmi_server/Cargo.toml | cut -d'"' -f2)

docker build -t "$REGISTRY/$IMAGE:$VERSION" -t "$REGISTRY/$IMAGE:latest" .
docker push "$REGISTRY/$IMAGE:$VERSION"
docker push "$REGISTRY/$IMAGE:latest"
