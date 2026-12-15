# ARA 568 — Crédito & Empréstimos
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara568 demo

serve: build
	./bin/ara568 serve

grafico: build
	./bin/ara568 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara568 grafico /tmp/grafico-568.svg
	diff assets/grafico.svg /tmp/grafico-568.svg

clean:
	cargo clean
