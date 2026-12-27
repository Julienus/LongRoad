#!/usr/bin/env bash
# Assemble un .apk à partir de la bibliothèque compilée.
# usage : emballe.sh <libjeu.so> <android.jar> <sortie.apk>   (aapt, zipalign et apksigner dans le PATH)
set -euo pipefail
ici="$(cd "$(dirname "$0")" && pwd)"; so="$(realpath "$1")"; jar="$(realpath "$2")"; sortie="$(realpath -m "$3")"
tmp="$(mktemp -d)"; mkdir -p "$tmp/lib/arm64-v8a"; cp "$so" "$tmp/lib/arm64-v8a/libjeu.so"
aapt package -f -M "$ici/AndroidManifest.xml" -S "$ici/res" -I "$jar" -F "$tmp/brut.apk"
(cd "$tmp" && aapt add brut.apk lib/arm64-v8a/libjeu.so)
zipalign -f 4 "$tmp/brut.apk" "$tmp/aligne.apk"
apksigner sign --ks "$ici/essai.keystore" --ks-pass pass:longueroute --ks-key-alias essai --min-sdk-version 26 --out "$sortie" "$tmp/aligne.apk"
apksigner verify --min-sdk-version 26 "$sortie"
echo "prêt : $sortie"
