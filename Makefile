build:
	cargo build --release
	wasm-pack build --target web
run:
	cargo run --release --bin server
