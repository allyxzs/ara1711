.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1711 demo
serve: build
	./bin/ara1711 serve
grafico: build
	./bin/ara1711 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1711 grafico /tmp/ara1711-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1711-grafico-check.svg
	./bin/ara1711 demo > /dev/null
	./bin/ara1711 plan exemplo/race.json > /dev/null
clean:
	cargo clean
