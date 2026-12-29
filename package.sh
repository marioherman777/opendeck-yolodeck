#!/bin/sh
# Packs the binaries found in dist/ into one installable plugin archive
set -e
id=io.github.marioherman777.yolodeck.sdPlugin
rm -rf build
mkdir -p "build/$id"
cp -r assets manifest.json LICENSE 40-opendeck-yolodeck.rules "build/$id/"
cp dist/opendeck-yolodeck-* "build/$id/"
chmod +x "build/$id"/opendeck-yolodeck-*
cd build && zip -r opendeck-yolodeck.plugin.zip "$id"
