#!/usr/bin/env bash
# KentOS CAD geliştirme makinesini temiz bir Ubuntu'da (26.04 / 26.10) baştan kurar.
#
# Kurulanlar:
#   - derleme araçları ve masaüstünün (Iced + wgpu) sistem kitaplıkları
#   - GDAL, PROJ, OpenCASCADE (geliştirme paketleriyle), LibreOffice, poppler, sqlite3 (bağımsız başvuruların ve
#     çapraz denetimlerin araçları)
#   - Rust (rust-toolchain.toml'daki sürüm, clippy, rustfmt)
#   - Node.js 24 ve pnpm 11.24.0 (betikler ve bağımlılık denetimi), GitHub CLI
#   - uv ve Python SDK'sının ortamı .run/py (maturin, ezdxf)
#   - OpenCASCADE başvuru aracı .run/occt_ref
#
# Kullanım (normal kullanıcıyla; gerektiğinde sudo sorar):
#   curl -fsSLO https://raw.githubusercontent.com/mcihad/kentos-cad/main/scripts/setup/ubuntu.sh   # depo özelse gh ile indirin
#   bash ubuntu.sh                 # hepsi
#   bash ubuntu.sh --skip gui,occt # bölüm atla: apt, gui, node, rust, repo, python, occt, tune, nvidia
#   bash ubuntu.sh --only rust     # yalnız bu bölümler
#
# Betik tekrar çalıştırılabilir: kurulu olanı atlar. Paket adı Ubuntu sürümünde yoksa uyarır ve sürer;
# sonunda kurulamayanları listeler.
set -euo pipefail

# --- Sürümler (depodaki dosyalarla aynı tutun) -----------------------------------------------------
NODE_MAJOR=24
PNPM_VERSION=11.24.0
REPO_URL="https://github.com/mcihad/kentos-cad.git"
PROJECTS="${KENTOS_PROJECTS:-$HOME/Projects}"
REPO="$PROJECTS/kentos-cad"

# --- Bölümler --------------------------------------------------------------------------------------
SKIP=""
ONLY=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --skip) SKIP="${2//,/ }"; shift 2 ;;
    --only) ONLY="${2//,/ }"; shift 2 ;;
    -h|--help) sed -n '2,20p' "$0"; exit 0 ;;
    *) echo "Bilinmeyen seçenek: $1 (--help)"; exit 2 ;;
  esac
done
want() {
  local s="$1"
  if [[ -n "$ONLY" ]]; then [[ " $ONLY " == *" $s "* ]]; return; fi
  [[ " $SKIP " != *" $s "* ]]
}

FAILED=()
say()  { printf '\n\033[1;34m==> %s\033[0m\n' "$*"; }
warn() { printf '\033[1;33m!! %s\033[0m\n' "$*"; }
have() { command -v "$1" >/dev/null 2>&1; }

if [[ $EUID -eq 0 ]]; then
  echo "Bu betiği root olarak değil, kendi kullanıcınızla çalıştırın (sudo kendisi sorar)."; exit 1
fi
. /etc/os-release
if [[ "${ID:-}" != "ubuntu" ]]; then warn "Ubuntu değil ($PRETTY_NAME); paket adları tutmayabilir."; fi
sudo -v

# Paketleri toplu kurar; toplu kurulum düşerse tek tek dener, bulunamayanları not eder.
apt_install() {
  local missing=()
  for p in "$@"; do dpkg -s "$p" >/dev/null 2>&1 || missing+=("$p"); done
  [[ ${#missing[@]} -eq 0 ]] && return 0
  if ! sudo DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends "${missing[@]}"; then
    for p in "${missing[@]}"; do
      sudo DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends "$p" \
        || { warn "kurulamadı: $p"; FAILED+=("apt:$p"); }
    done
  fi
}

# --- 1. Temel paketler ve sistem kitaplıkları -------------------------------------------------------
if want apt; then
  say "apt: temel araçlar, derleyiciler, masaüstü kitaplıkları"
  sudo apt-get update
  sudo DEBIAN_FRONTEND=noninteractive apt-get install -y software-properties-common
  sudo add-apt-repository -y universe >/dev/null 2>&1 || true
  sudo apt-get update
  apt_install \
    build-essential clang lld mold cmake ninja-build pkg-config git git-lfs curl wget ca-certificates gnupg \
    unzip zip xz-utils bzip2 jq ripgrep fd-find tree htop bc file util-linux zsh \
    libssl-dev libsqlite3-dev zlib1g-dev \
    `# Iced + wgpu + winit (X11 ve Wayland), yazı tipleri, Vulkan` \
    libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libx11-dev libx11-xcb-dev libxcursor-dev \
    libxrandr-dev libxi-dev libxinerama-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libgl1-mesa-dev libegl-dev libvulkan-dev vulkan-tools mesa-vulkan-drivers \
    libfontconfig-dev libfreetype-dev libharfbuzz-dev libdbus-1-dev libudev-dev \
    fonts-noto-core fonts-dejavu-core fonts-liberation \
    `# Python (pyo3, maturin, bağımsız başvurular)` \
    python3 python3-dev python3-venv python3-pip pipx \
    python3-numpy python3-mpmath python3-sympy python3-matplotlib python3-pil python3-jsonschema \
    python3-openpyxl python3-shapely python3-scipy \
    `# GDAL, PROJ, OpenCASCADE (geliştirme paketleriyle)` \
    gdal-bin libgdal-dev python3-gdal proj-bin proj-data libproj-dev python3-pyproj \
    libocct-foundation-dev libocct-modeling-data-dev libocct-modeling-algorithms-dev \
    libocct-data-exchange-dev libocct-ocaf-dev \
    `# çapraz denetimlerin araçları` \
    sqlite3 poppler-utils imagemagick inkscape \
    gh
fi

# --- 2. LibreOffice ---------------------------------------------------------------------------------
if want gui; then
  say "gui: LibreOffice Calc"
  apt_install libreoffice-calc
fi

# --- 3. Node.js ve pnpm ----------------------------------------------------------------------------
if want node; then
  say "node $NODE_MAJOR ve pnpm $PNPM_VERSION"
  if ! have node || [[ "$(node -p 'process.versions.node.split(".")[0]')" -lt $NODE_MAJOR ]]; then
    if curl -fsSL "https://deb.nodesource.com/setup_${NODE_MAJOR}.x" -o /tmp/nodesource_setup.sh; then
      sudo -E bash /tmp/nodesource_setup.sh && apt_install nodejs || FAILED+=("nodejs")
      rm -f /tmp/nodesource_setup.sh
    else
      apt_install nodejs npm
    fi
  fi
  if ! have pnpm || [[ "$(pnpm -v)" != "$PNPM_VERSION" ]]; then
    sudo npm install -g "pnpm@$PNPM_VERSION" || FAILED+=("pnpm")
  fi
fi

# --- 4. Rust -------------------------------------------------------------------------------------
if want rust; then
  say "rust (rustup), clippy, rustfmt"
  if ! have rustup && [[ ! -x "$HOME/.cargo/bin/rustup" ]]; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal
  fi
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
  # Depodaki rust-toolchain.toml'un sürümü; depo henüz yoksa bilinen sürüm.
  TOOLCHAIN="1.96.0"
  [[ -f "$REPO/rust-toolchain.toml" ]] && TOOLCHAIN="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$REPO/rust-toolchain.toml")"
  rustup toolchain install "$TOOLCHAIN" --profile minimal -c clippy -c rustfmt -c rust-analyzer
  rustup default "$TOOLCHAIN"
fi
[[ -f "$HOME/.cargo/env" ]] && . "$HOME/.cargo/env"

# --- 5. Depo -------------------------------------------------------------------------------------
if want repo; then
  say "depo: $REPO"
  mkdir -p "$PROJECTS"
  if [[ ! -d "$REPO/.git" ]]; then
    if have gh; then
      gh auth status >/dev/null 2>&1 || gh auth login --hostname github.com --git-protocol https --web
      gh repo clone mcihad/kentos-cad "$REPO"
    else
      git clone "$REPO_URL" "$REPO"
    fi
  fi
  git -C "$REPO" lfs install --local >/dev/null 2>&1 || true
fi

# --- 6. Python ortamları ---------------------------------------------------------------------------
if want python; then
  say "uv ve Python ortamı (.run/py)"
  if ! have uv; then curl -LsSf https://astral.sh/uv/install.sh | sh; fi
  export PATH="$HOME/.local/bin:$PATH"
  # Ubuntu'da paketi olmayan ya da eski olan kullanıcı paketleri (CLAUDE.md'deki betikler sistem Python'unu kullanır).
  for m in shapely openpyxl; do
    python3 -c "import $m" 2>/dev/null || python3 -m pip install --user --break-system-packages "$m" || FAILED+=("pip:$m")
  done
  if [[ -d "$REPO" ]]; then
    mkdir -p "$REPO/.run"
    # SDK'nın ortamı: maturin, ezdxf (bağımsız DXF okuyucusu), mypy; kentos paketi pnpm py:test ile derlenir.
    [[ -x "$REPO/.run/py/bin/python" ]] || uv venv --python /usr/bin/python3 "$REPO/.run/py"
    uv pip install --python "$REPO/.run/py/bin/python" "maturin>=1.9.4,<2" "ezdxf==1.4.5" numpy mypy fonttools
  fi
fi

# --- 7. OpenCASCADE başvuru aracı (tools/occt) ----------------------------------------------------
if want occt && [[ -f "$REPO/tools/occt/occt_ref.cpp" ]]; then
  say "OpenCASCADE başvuru aracı .run/occt_ref"
  inc=/usr/include/opencascade
  [[ -d "$inc" ]] || inc="$(dirname "$(find /usr/include -name Standard.hxx -print -quit 2>/dev/null)")"
  mkdir -p "$REPO/.run"
  g++ -std=c++17 -O2 "$REPO/tools/occt/occt_ref.cpp" -o "$REPO/.run/occt_ref" -I"$inc" \
    -lTKernel -lTKMath -lTKG2d -lTKG3d -lTKGeomBase -lTKGeomAlgo || FAILED+=("occt_ref")
fi

# --- 8. Masaüstünün tepkisi ----------------------------------------------------------------------
if want tune; then
  say "tune: sysctl, açılış, güç profili"
  sudo tee /etc/sysctl.d/80-kentos-desktop.conf >/dev/null <<'EOF'
# KentOS geliştirme makinesi: masaüstünün tepkisi ve büyük depo.
# Kirli sayfalar küçük parçalarla yazılır: derlemenin GB'lık yazmaları arayüzü dondurmaz.
vm.dirty_background_bytes = 268435456
vm.dirty_bytes = 1073741824
# Dizin ve inode önbelleği daha uzun tutulur: depoda gezinme, cargo ve git hızlanır.
vm.vfs_cache_pressure = 50
# rust-analyzer ve editörler büyük depoyu izleyebilsin.
fs.inotify.max_user_watches = 524288
fs.inotify.max_user_instances = 1024
EOF
  sudo sysctl -q --system
  # Zram (systemd-zram-generator) yoksa kur: takas diske değil sıkıştırılmış belleğe gider.
  apt_install systemd-zram-generator
  # Açılışta ağın bağlanmasını beklemek ~5 s; masaüstü beklemeden de çalışır.
  sudo systemctl disable NetworkManager-wait-online.service >/dev/null 2>&1 || true
  sudo systemctl enable --now fstrim.timer >/dev/null 2>&1 || true
  # Prize takılıyken başarım profili (powerprofilesctl set balanced ile geri döner).
  if have powerprofilesctl && grep -qx 1 /sys/class/power_supply/A*/online 2>/dev/null; then
    powerprofilesctl set performance || true
  fi
fi

# --- 9. NVIDIA sürücüsü (isteğe bağlı) ------------------------------------------------------------
if want nvidia && lspci 2>/dev/null | grep -qi nvidia; then
  say "NVIDIA sürücüsü (ubuntu-drivers)"
  apt_install ubuntu-drivers-common
  sudo ubuntu-drivers install || FAILED+=("nvidia")
fi

# --- Özet ----------------------------------------------------------------------------------------
say "Bitti"
for t in rustc cargo node pnpm uv gdalinfo projinfo soffice gh; do
  if have "$t"; then printf '  %-14s %s\n' "$t" "$("$t" --version 2>/dev/null | head -1)"; else printf '  %-14s —\n' "$t"; fi
done
if [[ ${#FAILED[@]} -gt 0 ]]; then
  warn "Kurulamayanlar: ${FAILED[*]}"
  echo "Bunları elle kurun ya da betiği yeniden çalıştırın (--only <bölüm>)."
fi
cat <<'EOT'

Sonraki adımlar:
  1. Oturumu kapatıp açın (PATH: ~/.cargo/bin, ~/.local/bin).
  2. cd ~/Projects/kentos-cad && make            # komut listesi
  3. cargo build -p kentos-cad
  4. pnpm py:test                                # Python SDK'sını derler ve sınar
  5. Yedekten geri koyun: ~/.config/kentos-cad, ~/.local/share/kentos-cad, ~/.claude (bellek).
EOT
