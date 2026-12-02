.PHONY: build
build:
	cargo build
	cargo build --release

.PHONY: runtty
runtty: build
	./target/release/rusty-apple -t tty -c ascii -w 120 -h 80

.PHONY: runtg
runtg: build
	./target/release/rusty-apple -t tg -c emoji tg -w 15 -h 10

.PHONY: compose
compose:
	docker compose up --build -d

.PHONY: decompose
decompose:
	docker compose down
