#!/bin/bash
set -e

echo "Building Rust WASM..."
wasm-pack build --target web --release

echo "Creating dist directory..."
rm -rf dist
mkdir dist

echo "Copying files..."
cp index.html dist/
cp index.js dist/
cp style.css dist/
cp -r pkg dist/

echo "Build complete! The 'dist' directory contains the files to deploy."
echo "Upload the contents of 'dist' to your shared web hosting (public_html)."
