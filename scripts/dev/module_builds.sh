#!/usr/bin/env bash
# Tek modüllü derlemeler (ADR 8054 §11, ADR 9401 §12): uygulama katmanı, başsız konak ve MCP modülsüz ve her modülle
# tek tek derlenir; yalnız uygulama katmanının çekirdeğine bağlanan iki crate (kentos-postgis, modülsüz kentos-plot)
# kendi başına derlenir. Hata da uyarı da kırmızıdır.
#
# Bütün çalışma alanı derlenince Cargo özellikleri birleştirir ve her modül açılır: bir modülün kodunu koşulsuz anan
# çekirdek dosyası orada derlenir, tek modüllü programda derlenmez. Bu betik o derlemeleri ayrı ayrı yapar.
#
#   scripts/dev/svc.sh heavy scripts/dev/module_builds.sh     # ya da: make check-modules
set -u
cd "$(dirname "$0")/../.."

status=0
check() {
  local out problems code
  out=$(cargo check -q "$@" --message-format=short 2>&1)
  code=$?
  problems=$(printf '%s\n' "$out" | grep -E ': (error|warning)' || true)
  if [ "$code" -ne 0 ] || [ -n "$problems" ]; then
    echo "KIRMIZI  cargo check $*"
    printf '%s\n' "${problems:-$out}" | head -20
    status=1
  else
    echo "yeşil    cargo check $*"
  fi
}

check -p kentos-postgis
check -p kentos-plot --no-default-features
for package in kentos-native-application kentos-headless kentos-mcp; do
  check -p "$package" --no-default-features
  for module in arch map gis road; do
    check -p "$package" --no-default-features --features "mod-$module"
  done
done

if [ "$status" -eq 0 ]; then
  echo "Tek modüllü derlemeler temiz."
else
  echo "Tek modüllü derlemelerde sorun var: bir modülün kodunu anan yer o modülün özelliğinin (mod-…) arkasına alınır."
fi
exit "$status"
