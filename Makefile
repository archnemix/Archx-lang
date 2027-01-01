# Convenience developer targets for building, testing, running, and inspecting Archx LLVM IR.

.PHONY: build test run ir check clean

build:
	cargo build --release

test:
	cargo test

run: build
	./target/release/archx examples/hello.archx.lang --run

ir: build
	./target/release/archx examples/hello.archx.lang --emit-ir

# Source gates. The generated-document drift gates (gen_dialect_matrix, gen_error_codes,
# grammar_gen/test_grammar, gen_limitations, gen_tracker) are intentionally not run while
# docs/ is removed; the generators stay in tools/ and the gates return when docs are
# regenerated.
check: build
	./target/release/archx fmt --check
	python3 tools/check_test_count.py
	python3 tools/check_binaries.py

clean:
	cargo clean
