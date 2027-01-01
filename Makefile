.PHONY: setup run test szenarien lint format format-check dod check release release-dry-run deploy \
	docker-build image-rauchtest clean help
.PHONY: release-local release-dry-run-local
.PHONY: django-dod

# Karteikarten läuft als Rust-Dienst (rust/, KK-25, Umschalt-PR KK-37). Die Django-Fassung unter
# src/ ist Archiv für den Rückweg (rust/docs/betrieb.md): Sie wird nicht mehr gebaut, nicht
# releast und nicht im Gate geprüft. Ihr Code bleibt, solange zwei Rust-Prüfungen darauf zeigen
# (Schema-Wächter auf die Migrationen, PWA-Test auf die alten JS-Dateien); entfernt wird sie mit
# einem eigenen Ticket nach Ende des Rückwegs.

# Auto-venv: PYTHON zeigt auf .venv/bin/python falls vorhanden, sonst system-python3. Python
# braucht die Rust-Fassung nur für die HTTP-Szenarien (features/http, tests/bdd/http), die Saat
# und pre-commit.
VENV := .venv
PYTHON ?= $(shell test -x $(VENV)/bin/python && echo $(VENV)/bin/python || echo python3)
PYTHON_VERSION := 3.15
SYS_PYTHON ?= python$(PYTHON_VERSION)

# =============================================================================
# Entwicklung
# =============================================================================

setup: ## venv für Szenarien und Hooks, dazu die gepinnten Rust-Werkzeuge
	@command -v $(SYS_PYTHON) >/dev/null || { echo "$(SYS_PYTHON) fehlt (z.B. 'uv python install $(PYTHON_VERSION)')."; exit 1; }
	test -x $(VENV)/bin/python || $(SYS_PYTHON) -m venv $(VENV)
	$(VENV)/bin/pip install -q -r requirements-dev.txt
	$(MAKE) --no-print-directory rust-setup
	mkdir -p data

run: rust-run ## Entwicklungsserver (Rust, Feature demo)

test: ## Rust-Tests ohne Datenbank
	@$(RUST_CARGO) cargo test --manifest-path $(RUST_MANIFEST) --workspace --all-features

szenarien: rust-szenarien ## Voller Lauf: alle Tests, HTTP-Szenarien gegen Rust, UI-Wächter, Stempel

lint: ## Python der Szenarien und Skripte (ruff)
	$(PYTHON) -m ruff check .
	$(PYTHON) -m ruff format --check .

format: ## Formatierung anwenden (Python und Rust)
	$(PYTHON) -m ruff format .
	@$(RUST_CARGO) cargo fmt --all --manifest-path $(RUST_MANIFEST)

format-check: ## Formatierung prüfen, ohne zu ändern
	$(PYTHON) -m ruff format --check .

# DAS Qualitätsgate — einziger Einstiegspunkt für den pre-push-Hook. GitHub Actions ist aus.
# Rust (fmt, clippy, Tests, arch, deny, machete) und ruff über den Python-Teil (Szenarien).
# Der volle Lauf mit HTTP-Szenarien ist `make szenarien`; der Push-Hook verlangt seinen Stempel.
dod: ## Definition of Done — DAS Gate
	$(MAKE) --no-print-directory lint
	$(MAKE) --no-print-directory rust-dod

check: dod ## Alias, weil der Name in Doku und Fingern verankert ist

# Archiv: das alte Python-Gate der Django-Fassung, nur für einen Rückweg-Fix (Tag v1.6.x).
django-dod: ## Archiv: Django-Fassung prüfen (Rückweg), nicht im Gate
	DJANGO_SETTINGS_MODULE=config.settings $(PYTHON) manage.py check
	$(PYTHON) -m pyright
	DJANGO_SETTINGS_MODULE=config.settings $(PYTHON) manage.py makemigrations --check --dry-run
	DJANGO_SETTINGS_MODULE=config.settings $(PYTHON) -m pytest tests/ -q --ignore=tests/bdd
	$(PYTHON) -m pytest tests/bdd/http -p no:cacheprovider -q

# =============================================================================
# Image und Release (Vertrag mit infrastruktur/scripts/ship.sh und deploy-lokal.sh)
# =============================================================================

docker-build: ## Image bauen (Dockerfile an der Wurzel); letzte Zeile ist das Etikett
	rust/scripts/docker-bau.sh

image-rauchtest: ## Rauchtest gegen ein Image: make image-rauchtest IMAGE=<etikett>
	@test -n "$(IMAGE)" || { echo "Aufruf: make image-rauchtest IMAGE=<etikett> (aus make docker-build)"; exit 2; }
	scripts/image_rauchtest.sh "$(IMAGE)"

# Letzte Ausgabezeile = nächste Version ohne "v"; ship.sh liest genau die.
release-dry-run: ## Nächste Version anzeigen (git-cliff, schreibt nichts)
	@rust/scripts/release.sh --dry-run

release: ## Version (rust/Cargo.toml), CHANGELOG, Commit und Tag setzen, nach main pushen
	rust/scripts/release.sh

# Alte Namen aus der Zeit vor KK-10, damit Notizen und Gewohnheit nicht ins Leere laufen.
release-local: release ## Alias für release
release-dry-run-local: release-dry-run ## Alias für release-dry-run

deploy: ## Hinweis: ausgerollt wird nur ein Release, über ship.sh
	@echo "Kein direktes Deployment. Release und Ausrollen nach Unraid in einem Schritt:"
	@echo "  ~/git/infrastruktur/scripts/ship.sh ~/git/karteikarten"
	@echo "Zielangaben (Host, Container, Image, Compose-Pfad): app-info.yml -> app.deployment"

# =============================================================================
# Rust-Fassung (rust/docs/bauplan.md) — Ziele mit Präfix rust-
# =============================================================================
# Eigenes Build-Verzeichnis je Worktree über CARGO_TARGET_DIR (L2-rust-hex „Parallele Aufträge“).

.PHONY: rust-schnell rust-dod rust-szenarien rust-run rust-setup rust-arch \
	rust-deny rust-machete rust-abdeckung

RUST_MANIFEST = rust/Cargo.toml
RUST_CARGO = export PATH="$$HOME/.cargo/bin:$$PATH"; command -v cargo >/dev/null || { echo "cargo fehlt (rustup)"; exit 1; };

rust-schnell: ## Rust: nur fmt und clippy (Commit-Hook, wenige Sekunden)
	@$(RUST_CARGO) \
	cargo fmt --all --manifest-path $(RUST_MANIFEST) --check && \
	cargo clippy --manifest-path $(RUST_MANIFEST) --workspace --all-targets --all-features -- -D warnings

rust-dod: ## Rust: fmt, clippy (mit und ohne demo), Tests ohne Datenbank, arch, deny, machete
	@$(RUST_CARGO) \
	cargo fmt --all --manifest-path $(RUST_MANIFEST) --check && \
	cargo clippy --manifest-path $(RUST_MANIFEST) --workspace --all-targets --all-features -- -D warnings && \
	cargo clippy --manifest-path $(RUST_MANIFEST) -p karteikarten --all-targets -- -D warnings && \
	cargo test --manifest-path $(RUST_MANIFEST) --workspace --all-features && \
	rust/scripts/arch.sh && \
	cargo deny --manifest-path $(RUST_MANIFEST) check && \
	$(MAKE) --no-print-directory rust-machete

rust-szenarien: ## Rust: VOLLER Lauf (auch ignorierte Tests, HTTP-Szenarien gegen Rust), schreibt den Stempel für den Push-Hook
	rust/scripts/szenarien.sh

rust-run: ## Rust: Programm mit Speicher-Adapter starten (Feature demo)
	@$(RUST_CARGO) cargo run --manifest-path $(RUST_MANIFEST) -p karteikarten --features demo

rust-arch: ## Rust: Schichtregeln aus den Abhängigkeiten prüfen
	rust/scripts/arch.sh

rust-deny: ## Rust: Lizenzen, Advisories und Quellen (cargo deny)
	@$(RUST_CARGO) cargo deny --manifest-path $(RUST_MANIFEST) check

rust-machete: ## Rust: ungenutzte Abhängigkeiten finden (cargo-machete)
	@$(RUST_CARGO) command -v cargo-machete >/dev/null || { echo "cargo-machete fehlt: make rust-setup"; exit 1; }; \
	cd rust && cargo machete

rust-abdeckung: ## Rust: Zeilenabdeckung von Domain und Speicher-Adapter (nicht im Gate)
	@$(RUST_CARGO) command -v cargo-llvm-cov >/dev/null || { echo "cargo-llvm-cov fehlt: make rust-setup"; exit 1; }; \
	cargo llvm-cov --manifest-path $(RUST_MANIFEST) --workspace --all-features --ignore-filename-regex '(app/|tests/)'

# Werkzeug-Versionen stehen allein in rust/werkzeuge.env, die Toolchain in rust/rust-toolchain.toml.
-include rust/werkzeuge.env
# cargo install nur, wenn genau diese Version fehlt. $(1) Paket, $(2) Version, $(3) Zusätze
SQLX_CLI_OPTIONEN = --no-default-features --features rustls,sqlite
define rust_install
cargo install --list | grep -q '^$(1) v$(2):' || cargo install $(1) --locked --version =$(2) $(3)
endef

rust-setup: ## Rust: gepinnte Werkzeuge holen (cargo-deny, git-cliff, cargo-edit, machete, llvm-cov, sqlx-cli)
	@$(RUST_CARGO) true
	$(call rust_install,cargo-deny,$(CARGO_DENY_VERSION),)
	$(call rust_install,git-cliff,$(GIT_CLIFF_VERSION),)
	$(call rust_install,cargo-edit,$(CARGO_EDIT_VERSION),)
	$(call rust_install,cargo-machete,$(CARGO_MACHETE_VERSION),)
	$(call rust_install,sqlx-cli,$(SQLX_CLI_VERSION),$(SQLX_CLI_OPTIONEN))
	$(call rust_install,cargo-llvm-cov,$(CARGO_LLVM_COV_VERSION),)
	rustup component add llvm-tools-preview

# =============================================================================
# Aufräumen und Hilfe
# =============================================================================

clean: ## Build-Verzeichnis der Rust-Fassung und Python-Caches entfernen
	@$(RUST_CARGO) cargo clean --manifest-path $(RUST_MANIFEST)
	find . -type d -name __pycache__ -not -path './.venv/*' -exec rm -rf {} + 2>/dev/null || true

help: ## Diese Übersicht
	@grep -hE '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  %-22s %s\n", $$1, $$2}'
