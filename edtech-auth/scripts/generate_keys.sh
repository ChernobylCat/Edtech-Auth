#!/bin/bash
# Generate Ed25519 key pair for JWT signing
# Run this once during initial setup

set -e

KEYS_DIR="keys"

mkdir -p "$KEYS_DIR"

echo "Generating Ed25519 private key..."
openssl genpkey -algorithm Ed25519 -out "$KEYS_DIR/private.pem"

echo "Extracting public key..."
openssl pkey -in "$KEYS_DIR/private.pem" -pubout -out "$KEYS_DIR/public.pem"

echo "Setting permissions..."
chmod 600 "$KEYS_DIR/private.pem"
chmod 644 "$KEYS_DIR/public.pem"

echo "✅ Keys generated successfully!"
echo "   Private: $KEYS_DIR/private.pem"
echo "   Public:  $KEYS_DIR/public.pem"
echo ""
echo "⚠️  Keep private.pem SECRET! Never commit to git."
