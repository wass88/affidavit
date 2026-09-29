bin := "target/release/affidavit"

# 応募物に入れるファイル(target/ や gitignore 対象は入れない)
entry_files := "remarks.markdown authors.markdown LICENSE Dockerfile .dockerignore Cargo.toml Cargo.lock src lang examples tests README.md DESIGN.md PROOF.md BOOTSTRAP.md EXAMPLE-adder.md IMPLEMENTATION.md DECISIONS.md"

default: demo

build:
    cargo build --release

test:
    cargo test

# remarks.markdown の3デモ: 成功・Hello・偽証の拒否
demo: build
    printf 27 | {{bin}} lang/ram.lang.af examples/digitsum.prog.af
    printf 99 | {{bin}} lang/ram.lang.af examples/digitsum.prog.af
    {{bin}} lang/ram.lang.af examples/hello.prog.af < /dev/null
    -printf 27 | {{bin}} examples/perjury.lang.af examples/digitsum.prog.af

docker:
    docker build -t affidavit .
    printf 27 | docker run -i --rm affidavit lang/ram.lang.af examples/digitsum.prog.af
    docker run -i --rm affidavit lang/ram.lang.af examples/hello.prog.af < /dev/null

# entry.zip を作る(匿名性チェック付き)
zip:
    #!/usr/bin/env bash
    set -euo pipefail
    if grep -rIl -i -E 'wass|yamaguti|/Users/' {{entry_files}} | grep -v '^authors.markdown$'; then
        echo "identifying information found (only authors.markdown may name the author)" >&2
        exit 1
    fi
    rm -f entry.zip
    zip -q -r -X entry.zip {{entry_files}} -x '*.DS_Store'
    unzip -l entry.zip | tail -1
