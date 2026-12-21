#!/bin/bash
# Runs natively on ARM64 in the dated Debian Trixie build container.
set -euo pipefail
test "$(uname -m)" = aarch64
export DEBIAN_FRONTEND=noninteractive CARGO_BUILD_JOBS=2
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_HOME=/src/.cache/cargo
apt-get update
apt-get install --no-install-recommends -y build-essential cargo rustc rustfmt rust-clippy \
  ca-certificates git python3 pkg-config ffmpeg mtools xz-utils libgstreamer1.0-dev \
  libgstreamer-plugins-base1.0-dev libinput-dev libudev-dev libxkbcommon-dev \
  libfontconfig1-dev libgbm-dev
git config --global --add safe.directory "$PWD"
python3 tools/project_version.py check
python3 -m unittest discover -s tests -v
python3 tools/cargo.py fmt --all -- --check
python3 tools/cargo.py clippy --release --locked --all-targets -- -D warnings
python3 tools/cargo.py test --release --locked --all-targets
python3 tools/cargo.py clippy --release --locked --all-targets --features gui -- -D warnings
python3 tools/cargo.py test --release --locked --all-targets --features gui
python3 tools/cargo.py build --locked --release --features gui
mkdir -p .build/client/media
cp target/release/jellybox .build/client/jellybox
for number in 1 2 3; do
  ffmpeg -hide_banner -loglevel error -f lavfi -i "testsrc2=size=1280x720:rate=25" \
    -f lavfi -i "sine=frequency=$((number * 220)):sample_rate=48000" \
    -t 5 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -profile:v high -level:v 4.1 \
    -c:a aac -ac 2 -movflags +faststart ".build/client/media/test-$number.mp4"
done
python3 tools/client_bundle.py
tar -C .build/client -czf .build/client.tar.gz .
