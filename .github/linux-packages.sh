#!/bin/sh
# What Linux needs to build SpareSeat. Extra package names can follow.
set -e
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  build-essential cmake pkg-config patchelf file libclang-dev libwebkit2gtk-4.1-dev \
  libgtk-3-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev "$@"
