.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1547 demo
serve: build
	./bin/ara1547 serve
grafico: build
	./bin/ara1547 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1547 grafico /tmp/ara1547-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1547-grafico-check.svg
	./bin/ara1547 demo > /dev/null
	./bin/ara1547 notebook exemplo/clausulas.json > /dev/null
clean:
	cargo clean
