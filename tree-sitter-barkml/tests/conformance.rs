//! Differential tests against the hand-written parser in `barkml::syn`.
//!
//! Direction is one-way (see `README.md`): every document the strict Rust
//! syntax parser accepts must parse in tree-sitter with zero ERROR/MISSING
//! nodes. Tree-sitter is allowed to be more lenient.

use std::fs;
use std::path::{Path, PathBuf};

use logos::Logos;
use tree_sitter::Parser as TsParser;
use tree_sitter_barkml::LANGUAGE;

fn grammar_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn repo_dir() -> PathBuf {
    grammar_dir()
        .parent()
        .expect("grammar lives in a subdirectory of the repository")
        .to_path_buf()
}

fn collect_bml_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_bml_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "bml") {
            out.push(path);
        }
    }
    out.sort();
}

/// Runs the strict hand-written parser (syntax only; references are not
/// resolved, unlike `from_str`).
fn rust_accepts(source: &str) -> Result<(), String> {
    barkml::Parser::new("conformance", barkml::Token::lexer(source))
        .parse()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Parses with tree-sitter and describes the first ERROR or MISSING node.
fn tree_sitter_error(source: &str, parser: &mut TsParser) -> Option<String> {
    let tree = parser.parse(source, None).expect("no cancellation flag");
    let root = tree.root_node();
    if !root.has_error() {
        return None;
    }

    let mut cursor = root.walk();
    loop {
        let node = cursor.node();
        if node.is_error() || node.is_missing() {
            let text = &source[node.byte_range()];
            let range = node.range();
            return Some(format!(
                "{} `{text}` at line {} column {}",
                if node.is_missing() {
                    "MISSING"
                } else {
                    "ERROR"
                },
                range.start_point.row + 1,
                range.start_point.column + 1,
            ));
        }
        if cursor.goto_first_child() {
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return Some("has_error() reported an error but no node was found".into());
            }
        }
    }
}

fn assert_clean_in_both(path: &Path, source: &str, parser: &mut TsParser) {
    let rel = path
        .strip_prefix(repo_dir())
        .unwrap_or(path)
        .display()
        .to_string();
    if let Err(error) = rust_accepts(source) {
        panic!(
            "{rel} is not accepted by the Rust parser, so it does not belong in the valid corpus: {error}"
        );
    }
    if let Some(error) = tree_sitter_error(source, parser) {
        panic!("{rel} parses in Rust but tree-sitter produced {error}");
    }
}

#[test]
fn valid_documents_parse_clean_in_both() {
    let mut parser = TsParser::new();
    parser
        .set_language(&LANGUAGE.into())
        .expect("loading the BarkML grammar");

    // Snippets adapted from the README live in the grammar; the shipped
    // examples are read from the repository so they cannot drift.
    let mut files = Vec::new();
    collect_bml_files(&grammar_dir().join("test").join("valid"), &mut files);
    collect_bml_files(&repo_dir().join("examples"), &mut files);
    assert!(
        files.len() >= 8,
        "expected the README snippets and examples, found {} files",
        files.len()
    );

    for path in files {
        let source = fs::read_to_string(&path).unwrap();
        assert_clean_in_both(&path, &source, &mut parser);
    }
}

/// One `===`-delimited corpus case: its name, attributes and source text.
struct CorpusCase {
    name: String,
    attributes: Vec<String>,
    source: String,
}

fn is_delimiter(line: &str, marker: char) -> bool {
    line.len() >= 3 && line.chars().all(|c| c == marker)
}

/// Extracts the source blocks of a tree-sitter corpus file (the text between
/// the `===` header and the `---` divider), mirroring `tree-sitter test`.
fn corpus_cases(text: &str) -> Vec<CorpusCase> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut cases = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        if !is_delimiter(lines[index].trim_end(), '=') {
            index += 1;
            continue;
        }
        index += 1;
        let mut name = String::new();
        let mut attributes = Vec::new();
        while index < lines.len() && !is_delimiter(lines[index].trim_end(), '=') {
            let line = lines[index].trim_end();
            if let Some(attribute) = line.strip_prefix(':') {
                attributes.push(attribute.to_string());
            } else {
                name.push_str(line);
            }
            index += 1;
        }
        index += 1;

        let mut source = String::new();
        while index < lines.len() && !is_delimiter(lines[index].trim_end(), '-') {
            source.push_str(lines[index]);
            index += 1;
        }
        // The CLI strips a single trailing newline from the input.
        if source.ends_with('\n') {
            source.pop();
            if source.ends_with('\r') {
                source.pop();
            }
        }
        while index < lines.len() && !is_delimiter(lines[index].trim_end(), '=') {
            index += 1;
        }
        cases.push(CorpusCase {
            name: name.trim_end().to_string(),
            attributes,
            source,
        });
    }
    cases
}

#[test]
fn corpus_sources_are_valid_barkml() {
    let mut parser = TsParser::new();
    parser
        .set_language(&LANGUAGE.into())
        .expect("loading the BarkML grammar");

    let corpus_dir = grammar_dir().join("test").join("corpus");
    let mut files = Vec::new();
    collect_txt_files(&corpus_dir, &mut files);
    assert!(
        files.len() >= 5,
        "expected the corpus files, found {}",
        files.len()
    );

    for path in files {
        let file_name = path.file_name().unwrap().to_string_lossy();
        // 04-errors documents error recovery, not parity (README: D3).
        if file_name.starts_with("04") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let cases = corpus_cases(&text);
        assert!(
            !cases.is_empty(),
            "{} contains no corpus cases",
            path.display()
        );
        for case in &cases {
            assert!(
                !case.attributes.iter().any(|a| a == "error"),
                "{} :: {} is marked :error but lives outside 04-errors",
                file_name,
                case.name
            );
            assert_clean_in_both(&path, &case.source, &mut parser);
        }
    }
}

fn collect_txt_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "txt") {
            out.push(path);
        }
    }
    out.sort();
}

#[test]
fn examples_corpus_mirrors_the_examples_directory() {
    let mut files = Vec::new();
    collect_bml_files(&repo_dir().join("examples"), &mut files);
    assert!(!files.is_empty(), "no examples found");

    let corpus = fs::read_to_string(
        grammar_dir()
            .join("test")
            .join("corpus")
            .join("05-examples.txt"),
    )
    .expect("05-examples.txt");
    let cases = corpus_cases(&corpus);
    let sources: Vec<&str> = cases.iter().map(|case| case.source.as_str()).collect();
    assert_eq!(
        sources.len(),
        files.len(),
        "05-examples.txt must contain one case per example"
    );

    for path in files {
        let source = fs::read_to_string(&path).unwrap();
        // Corpus inputs start with the blank line after the `===` header.
        let source = source.strip_suffix('\n').unwrap_or(&source);
        assert!(
            sources
                .iter()
                .any(|case| case.strip_prefix('\n') == Some(source)),
            "{} changed: update test/corpus/05-examples.txt (e.g. `tree-sitter test --update`)",
            path.display()
        );
    }
}

#[test]
fn tree_sitter_error_detection_is_live() {
    let mut parser = TsParser::new();
    parser
        .set_language(&LANGUAGE.into())
        .expect("loading the BarkML grammar");

    assert!(rust_accepts("ok = 1\n").is_ok());
    assert_eq!(tree_sitter_error("ok = 1\n", &mut parser), None);

    // `string` is a keyword and cannot name an assignment.
    assert!(rust_accepts("string = 1\n").is_err());
    assert!(
        tree_sitter_error("string = 1\n", &mut parser).is_some_and(|e| e.starts_with("ERROR")),
        "expected an ERROR node for a keyword used as an identifier"
    );

    // A missing `}` is reported as a MISSING node.
    assert!(rust_accepts("a {\n  b = 1\n").is_err());
    assert!(
        tree_sitter_error("a {\n  b = 1\n", &mut parser).is_some_and(|e| e.starts_with("MISSING")),
        "expected a MISSING node for an unterminated block"
    );
}

#[test]
fn known_leniencies_parse_clean() {
    let mut parser = TsParser::new();
    parser
        .set_language(&LANGUAGE.into())
        .expect("loading the BarkML grammar");

    // Documented divergences (README): rejected by the logos lexer, accepted
    // by tree-sitter. They must stay clean so highlighting survives typos.
    for source in [
        "x =5\n",
        "floating:f32 = 3.14\n",
        "#",
        "a = f\"{ x.y }\"\n",
        "x = app[]\n",
    ] {
        assert!(
            rust_accepts(source).is_err(),
            "{source:?} unexpectedly parses in Rust"
        );
        assert_eq!(
            tree_sitter_error(source, &mut parser),
            None,
            "{source:?} should be a clean tree-sitter parse"
        );
    }
}
