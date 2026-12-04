fn main() {
    let src_dir = std::path::Path::new("src");

    let mut c_config = cc::Build::new();
    c_config.std("c11").include(src_dir);

    #[cfg(target_env = "msvc")]
    c_config.flag("-utf-8");

    if std::env::var("TARGET").unwrap() == "wasm32-unknown-unknown" {
        let Ok(wasm_headers) = std::env::var("DEP_TREE_SITTER_LANGUAGE_WASM_HEADERS") else {
            panic!(
                "Environment variable DEP_TREE_SITTER_LANGUAGE_WASM_HEADERS must be set by the language crate"
            );
        };

        c_config.include(&wasm_headers);
    }

    let parser_path = src_dir.join("parser.c");
    c_config.file(&parser_path);
    println!("cargo:rerun-if-changed={}", parser_path.to_str().unwrap());

    let scanner_path = src_dir.join("scanner.c");
    if scanner_path.exists() {
        c_config.file(&scanner_path);
        println!("cargo:rerun-if-changed={}", scanner_path.to_str().unwrap());
    }

    c_config.compile("tree-sitter-barkml");

    // Same shape as `tree-sitter generate --bindings rust`: each query file
    // that exists enables the matching constant in lib.rs.
    for (cfg, path) in [
        ("with_highlights_query", "queries/highlights.scm"),
        ("with_injections_query", "queries/injections.scm"),
        ("with_locals_query", "queries/locals.scm"),
        ("with_tags_query", "queries/tags.scm"),
    ] {
        println!("cargo:rustc-check-cfg=cfg({cfg})");
        if std::path::Path::new(path).exists() {
            println!("cargo:rustc-cfg={cfg}");
        }
    }
}
