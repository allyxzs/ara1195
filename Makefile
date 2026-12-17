.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1195 demo
serve: build
	./bin/ara1195 serve
grafico: build
	./bin/ara1195 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1195 grafico /tmp/ara1195-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1195-grafico-check.svg
	./bin/ara1195 demo > /dev/null
	./bin/ara1195 check exemplo/kit.json > /dev/null
clean:
	cargo clean
