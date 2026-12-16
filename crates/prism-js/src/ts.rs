use std::path::Path;

use oxc::allocator::Allocator;
use oxc::codegen::Codegen;
use oxc::parser::Parser;
use oxc::semantic::SemanticBuilder;
use oxc::span::SourceType;
use oxc::transformer::{JsxOptions, JsxRuntime, TransformOptions, Transformer, TypeScriptOptions};

/// Transpiles TypeScript / TSX / JSX source code to ES2022 JavaScript in pure Rust via OXC.
pub fn transpile_ts(filename: &str, source: &str) -> Result<String, String> {
    let allocator = Allocator::default();
    let path = Path::new(filename);
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::tsx());

    let parsed = Parser::new(&allocator, source, source_type).parse();
    if !parsed.diagnostics.is_empty() {
        let msgs: Vec<String> = parsed.diagnostics.iter().map(|e| e.to_string()).collect();
        return Err(format!(
            "TypeScript parse error in {filename}:\n{}",
            msgs.join("\n")
        ));
    }

    let mut program = parsed.program;
    let scoping = SemanticBuilder::new()
        .build(&program)
        .semantic
        .into_scoping();

    let options = TransformOptions {
        typescript: TypeScriptOptions::default(),
        jsx: JsxOptions {
            runtime: JsxRuntime::Classic,
            pragma: Some("prism.h".to_string()),
            pragma_frag: Some("prism.Fragment".to_string()),
            ..Default::default()
        },
        ..Default::default()
    };

    let ret =
        Transformer::new(&allocator, path, &options).build_with_scoping(scoping, &mut program);
    if !ret.diagnostics.is_empty() {
        let msgs: Vec<String> = ret.diagnostics.iter().map(|e| e.to_string()).collect();
        return Err(format!(
            "TypeScript transform error in {filename}:\n{}",
            msgs.join("\n")
        ));
    }

    Ok(Codegen::new().build(&program).code)
}
