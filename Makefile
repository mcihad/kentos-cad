# KentOS CAD geliştirme komutları. `make` (ya da `make help`) hepsini gruplarıyla listeler.
#
# Servisler (masaüstü, arayüz vitrini) arka planda, kendi
# süreç gruplarında çalışır: PID'leri ve günlükleri .run/ altındadır; `make stop`
# hepsini (bütün alt süreçleriyle) kapatır, `make status` neyin çalıştığını gösterir.
#
# Ağır işler (cargo, ölçüm, derleme) /tmp/kentos-heavy.lock kilidiyle
# sırayla çalışır: iki terminalden aynı anda başlatılırsa ikincisi bekler, makine
# kilitlenmez (CLAUDE.md §2). Kilitsiz çalıştırmak için: make test-rust HEAVY=
#
# Değiştirilebilir değerler:
#   LABEL         ölçüm raporunun etiketi (latest)
#   FILE          desktop-snapshot'ın çizeceği DWG ya da DXF dosyası (boşsa açık çizim yok)

SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help
MAKEFLAGS += --no-print-directory

LABEL ?= latest
FILE ?=

SVC := $(CURDIR)/scripts/dev/svc.sh
HEAVY ?= $(SVC) heavy

.PHONY: help doctor \
		down desktop desktop-release showcase stop stop-desktop stop-showcase \
		status logs logs-desktop \
		build-rust build-desktop catalog \
		check verify guard test-rust test-desktop test-python fixtures-changed fixtures-check fmt fmt-check arch ui-snapshots desktop-snapshot \
		clean clean-rust

##@ Yardım

help: ## Bu listeyi gösterir (varsayılan hedef)
	@awk 'BEGIN { FS = ":.*## " } \
	  /^##@/ { printf "\n\033[1m%s\033[0m\n", substr($$0, 5) } \
	  /^[a-zA-Z0-9_.-]+:.*## / { printf "  \033[36m%-17s\033[0m %s\n", $$1, $$2 }' $(MAKEFILE_LIST)
	@printf "\nDeğişkenler: Makefile'ın başı. Servis günlükleri: .run/<servis>.log\n"

##@ Kurulum

doctor: ## Araç sürümlerini ve servisleri gösterir
	@echo "Araçlar:"
	@for c in "rustc --version" "cargo --version" "node --version"; do \
	  printf "  %-24s %s\n" "$${c%% *}" "$$($$c 2>/dev/null | head -1 || echo yok)"; done
	@echo "Servisler:"; $(SVC) status

##@ Servisler (arka planda; durdurmak: make stop, günlükler: make logs)

down: stop ## Her şeyi durdurur (make stop ile aynı)

desktop: ## Masaüstü programı kentos-cad (FILE=çizim dosyası)
	@cargo update -q -p acadrust
	@$(HEAVY) cargo build -q -p kentos-cad
	@$(HEAVY) python3 scripts/desktop/bundle_sdk.py target/debug --debug --if-older
	@$(SVC) start desktop target/debug/kentos-cad $(FILE)

desktop-release: ## Masaüstü programını release derler
	cargo update -q -p acadrust
	$(HEAVY) cargo build --release -p kentos-cad -j 10
	$(HEAVY) python3 scripts/desktop/bundle_sdk.py target/release --if-older
	@echo "• target/release/kentos-cad"

showcase: ## Arayüz bileşenleri vitrini (apps/ui-showcase)
	@$(HEAVY) cargo build -q -p kentos-ui-showcase
	@$(SVC) start showcase target/debug/kentos-ui-showcase

stop: ## Bütün servisleri durdurur (masaüstü, vitrin)
	@$(SVC) stop

stop-desktop: ## Masaüstü uygulamasını kapatır
	@$(SVC) stop desktop

stop-showcase: ## Arayüz vitrinini kapatır
	@$(SVC) stop showcase

status: ## Çalışan servisler
	@echo "Servisler:"; $(SVC) status
	@echo "Durdurmak: make stop · Günlükler: make logs"

logs: ## Bütün servis günlüklerini izler (Ctrl+C çıkar)
	@ls .run/*.log >/dev/null 2>&1 || { echo "• henüz günlük yok"; exit 0; }
	@tail -n 40 -F .run/*.log

logs-desktop: ## Masaüstü uygulamasının günlüğü
	@tail -n 60 -F .run/desktop.log

##@ Derleme

build-rust: ## Ortak Rust crate'lerini derler (masaüstü hariç)
	$(HEAVY) cargo build

build-desktop: ## Masaüstü programını (kentos-cad), arayüz kütüphanesini ve vitrini derler
	cargo update -q -p acadrust
	$(HEAVY) cargo build -p kentos-ui -p kentos-ui-showcase -p kentos-cad

catalog: ## Ürün komutu katalogunu yeniden yazar (ADR 0013; farkı okuyup commit edin)
	$(HEAVY) env KENTOS_WRITE_CATALOG=1 cargo test -q -p kentos-commands catalog

##@ Test ve denetim (sırayla, ağır iş kilidiyle)

check: ## Hızlı takım: guard + test-rust + test-desktop
	@$(MAKE) guard test-rust test-desktop

verify: ## Commit öncesi tam takım: check + masaüstü derlemesi
	@$(MAKE) check build-desktop

test-rust: ## cargo test + clippy + bağımlılık yönü
	$(HEAVY) cargo test
	$(HEAVY) cargo clippy --all-targets -- -D warnings
	node scripts/arch/deps.mjs
	python3 scripts/dev/source_size.py

# The packages of the program's window; the rest is the workspace's default members (test-rust).
DESKTOP := -p kentos-ui -p kentos-ui-showcase -p kentos-render-wgpu -p kentos-sheet-ui -p kentos-desktop \
	-p kentos-desktop-arch -p kentos-cad

test-desktop: ## Arayüz kütüphanesi, vitrin ve masaüstü testleri + clippy
	$(HEAVY) env RUST_MIN_STACK=67108864 cargo test $(DESKTOP)
	$(HEAVY) cargo clippy $(DESKTOP) --all-targets -- -D warnings

test-python: ## Python SDK: üreteç güncel mi, maturin'le derleme (.run/py), testler, clippy
	$(HEAVY) sh scripts/python/test.sh

fixtures-changed: ## Yalnız değişenin ortak komut durumları (BASE=origin/main, FILES=a,b; eşlenemeyen değişiklikte hepsi)
	$(HEAVY) node scripts/dev/changed-fixtures.mjs

fixtures-check: ## Bütün üreteçlerin --check'i sabit Python ortamında; özet: yeşil, kırmızı, koşamayan (ADR 9303; ONLY=ad, JOBS=4)
	$(HEAVY) scripts/fixtures/py scripts/fixtures/check_all.py $(if $(JOBS),-j $(JOBS),) $(ONLY)

fmt: ## Rust kaynaklarını biçimler
	cargo fmt --all

fmt-check: ## Rust biçim denetimi
	cargo fmt --all -- --check

# The guards that need no build (docs/adr/9400 §4): every one runs, so one red does not hide the others.
GUARDS := "node scripts/arch/deps.mjs" \
	"python3 scripts/dev/source_size.py" \
	"python3 scripts/dev/module_deps.py --check" \
	"python3 scripts/cad/manifest.py --check" \
	"python3 scripts/dev/removed_paths.py" \
	"python3 scripts/dev/platform_math.py" \
	"python3 scripts/dev/geometry_counts.py" \
	"python3 scripts/dev/kcad_frozen.py" \
	"python3 scripts/dev/ribbon_rules.py" \
	"cargo fmt --all -- --check -l"

guard: ## Derleme istemeyen bütün bekçiler: bağımlılık yönü, kaynak boyu, modül bağları, CAD manifesti, kaldırılanlar, platform matematiği, geometrinin ortak temelden kopyaları, belge şemasının donması, şeridin kuralları, biçim (ADR 9390, 9400, 9402, 9403, 9404, 9406)
	@fail=0; \
	for step in $(GUARDS); do \
	  echo "• $$step"; $$step || fail=1; \
	done; \
	if [ $$fail = 0 ]; then echo "Bekçiler yeşil."; else echo "Bekçiler kırmızı: yukarıdakileri düzeltin."; exit 1; fi

arch: guard ## make guard ile aynı (eski ad)

ui-snapshots: ## Arayüz vitrinini ekransız çizer, başvuru görüntüleriyle karşılaştırır
	$(HEAVY) cargo build -q -p kentos-ui-showcase
	$(HEAVY) node scripts/ui/snapshots.mjs

desktop-snapshot: ## Masaüstü penceresini görüntüye çizer: .run/desktop.png (FILE=çizim.dwg; çizim alanı wgpu ister)
	$(HEAVY) cargo build -q -p kentos-cad
	mkdir -p .run && KENTOS_SNAPSHOT_BACKEND=wgpu target/debug/kentos-cad snapshot .run/desktop.png $(FILE)
	@echo "• .run/desktop.png"

##@ Temizlik

clean: ## Servisleri durdurur; .run/ (günlükler, resimler) silinir
	@$(SVC) stop
	rm -rf .run

clean-rust: ## cargo clean: bütün Rust derleme çıktısı (sonraki derleme uzun sürer)
	cargo clean
