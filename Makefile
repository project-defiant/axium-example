watch_test:
	cargo watch -q -c -w tests/ -x "test -q quick_dev -- --nocapture"

watch_src:
	cargo watch -q -c -w src/ -x run
