#!/bin/sh
# Rebuild the distributable package after adding translations.
set -e
cd /d/tmp/poe2-thai
python -I -X utf8 scripts/export_package.py
(cd installer && cargo build --release 2>&1 | grep -E "^error|Finished")
cp installer/target/release/poe2-indonesia.exe dist/PoE2-Bahasa-Indonesia/PoE2-Indonesia.exe
echo "package ready: D:\\tmp\\poe2-thai\\dist\\PoE2-Bahasa-Indonesia"
