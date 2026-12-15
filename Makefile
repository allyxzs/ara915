# ARA 915
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara915 demo

grafico: build
	./bin/ara915 grafico assets/grafico.svg

serve: build
	./bin/ara915 serve

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara915 grafico /tmp/ara915-grafico-check.svg
	diff assets/grafico.svg /tmp/ara915-grafico-check.svg
	./bin/ara915 demo > /dev/null

clean:
	cargo clean
