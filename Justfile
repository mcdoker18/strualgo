default: fmt lint test

test:
	cargo test

fmt:
	cargo fmt

lint:
	cargo clippy --tests

[group: 'bench']
bench:
	cargo bench

[group: 'bench']
bench-report:
	xdg-open target/criterion/report/index.html
