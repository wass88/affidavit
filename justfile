bin := "target/release/affidavit"
lang := "lang/notary"
bf_hello := "++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..+++.>>.<-.<.+++.------.--------.>>+.>++.!"

# 応募物に入れるファイル(target/ や gitignore 対象は入れない)
entry_files := "remarks.markdown authors.markdown LICENSE README.md Dockerfile .dockerignore Cargo.toml Cargo.lock src lang examples tests tasks justfile"

default: demo

build:
    cargo build --release

test:
    cargo test --release

# 全デモ: 成功例と偽証の拒否
demo: build
    {{bin}} {{lang}} examples/hello.prog.af < /dev/null
    {{bin}} {{lang}} examples/fizzbuzz.prog.af < /dev/null | tail -5
    {{bin}} {{lang}} examples/primes.prog.af < /dev/null | tr '\n' ' '; echo
    printf 27 | {{bin}} {{lang}} examples/digitsum.prog.af
    printf stressed | {{bin}} {{lang}} examples/reverse.prog.af; echo
    printf 'notarized\n' | {{bin}} {{lang}} examples/cat.prog.af
    printf '{{bf_hello}}' | {{bin}} {{lang}} examples/bf.prog.af
    -printf 27 | {{bin}} lang/notary/spec.af examples/perjury.impl.af lang/notary/proof.af examples/digitsum.prog.af

verify: build
    {{bin}} verify {{lang}} examples/hello.prog.af

docker:
    docker build -t affidavit .
    docker run -i --rm affidavit {{lang}} examples/hello.prog.af < /dev/null
    docker run -i --rm affidavit {{lang}} examples/fizzbuzz.prog.af < /dev/null | tail -3
    printf '{{bf_hello}}' | docker run -i --rm affidavit {{lang}} examples/bf.prog.af
    -printf 27 | docker run -i --rm affidavit lang/notary/spec.af examples/perjury.impl.af lang/notary/proof.af examples/digitsum.prog.af

# entry.zip を作る(匿名性チェック付き)
zip:
    #!/usr/bin/env bash
    set -euo pipefail
    if grep -rIl -i -E 'wass|yamaguti|/Users/' {{entry_files}} | grep -v -E '^(authors.markdown|justfile)$'; then
        echo "identifying information found (only authors.markdown may name the author)" >&2
        exit 1
    fi
    rm -f entry.zip
    zip -q -r -X entry.zip {{entry_files}} -x '*.DS_Store'
    unzip -l entry.zip | tail -1
