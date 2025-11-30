build:
	cargo build --release
	wasm-pack build --release --target web
run:
	cargo run --release --bin server
