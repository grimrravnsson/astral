// compiler.rs - Compilateur A.S.T.R.A.L complet

use std::path::{Path, PathBuf};
use std::error::Error;

mod lexer;
mod ast;
mod parser;
mod semantic;
mod codegen;
mod linker;
mod runtime;
mod stdlib;

use lexer::Lexer;
use parser::Parser;
use semantic::SemanticAnalyzer;
use codegen::CodeGenerator;
use linker::{Linker, LinkerConfig, OptimizationLevel};
use inkwell::context::Context;

pub struct CompilerConfig {
    pub input_file: PathBuf,
    pub output_file: PathBuf,
    pub optimization_level: OptimizationLevel,
    pub emit_llvm_ir: bool,
    pub emit_assembly: bool,
    pub is_no_std: bool,
    pub target_triple: String,
}

impl Default for CompilerConfig {
    fn default() -> Self {
        CompilerConfig {
            input_file: PathBuf::from("main.astral"),
            output_file: PathBuf::from("a.out"),
            optimization_level: OptimizationLevel::O2,
            emit_llvm_ir: false,
            emit_assembly: false,
            is_no_std: false,
            target_triple: "x86_64-unknown-linux-gnu".to_string(),
        }
    }
}

pub struct Compiler {
    config: CompilerConfig,
}

impl Compiler {
    pub fn new(config: CompilerConfig) -> Self {
        Compiler { config }
    }

    pub fn compile(&self) -> Result<(), Box<dyn Error>> {
        println!("🚀 A.S.T.R.A.L Compiler v1.0");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

        // Étape 1: Lecture du code source
        println!("\n[1/6] Reading source file...");
        let source_code = std::fs::read_to_string(&self.config.input_file)?;
        println!("✓ Source file read ({} bytes)", source_code.len());

        // Étape 2: Analyse lexicale
        println!("\n[2/6] Lexical analysis...");
        let mut lexer = Lexer::new(&source_code);
        let tokens = lexer.tokenize()
            .map_err(|e| format!("Lexer error: {}", e))?;
        println!("✓ {} tokens generated", tokens.len());

        // Étape 3: Analyse syntaxique
        println!("\n[3/6] Syntax analysis...");
        let mut parser = Parser::new(tokens);
        let program = parser.parse()
            .map_err(|e| format!("Parser error: {}", e))?;
        println!("✓ AST generated successfully");

        // Étape 4: Analyse sémantique
        println!("\n[4/6] Semantic analysis...");
        let mut analyzer = SemanticAnalyzer::new();
        analyzer.analyze(&program)
            .map_err(|errors| {
                let mut msg = String::from("Semantic errors:\n");
                for err in errors {
                    msg.push_str(&format!("  - {}\n", err));
                }
                msg
            })?;
        println!("✓ Type checking passed");

        // Étape 5: Génération de code
        println!("\n[5/6] Code generation...");
        let context = Context::create();
        let mut codegen = CodeGenerator::new(&context, "astral_module");
        codegen.generate(&program)
            .map_err(|e| format!("CodeGen error: {}", e))?;
        println!("✓ LLVM IR generated");

        // Émettre LLVM IR si demandé
        if self.config.emit_llvm_ir {
            let ir_path = self.config.output_file.with_extension("ll");
            std::fs::write(&ir_path, codegen.print_ir())?;
            println!("✓ LLVM IR written to {:?}", ir_path);
        }

        // Générer le fichier objet
        let obj_path = self.config.output_file.with_extension("o");
        codegen.compile_to_object(&self.config.target_triple, &obj_path)?;
        println!("✓ Object file generated");

        // Émettre assembleur si demandé
        if self.config.emit_assembly {
            let asm_path = self.config.output_file.with_extension("s");
            codegen.compile_to_assembly(&self.config.target_triple, &asm_path)?;
            println!("✓ Assembly written to {:?}", asm_path);
        }

        // Étape 6: Linkage
        println!("\n[6/6] Linking...");
        let linker_config = LinkerConfig {
            output_path: self.config.output_file.clone(),
            object_files: vec![obj_path],
            library_paths: vec![],
            libraries: if !self.config.is_no_std {
                vec!["m".to_string(), "pthread".to_string()]
            } else {
                vec![]
            },
            is_static: false,
            is_no_std: self.config.is_no_std,
            target_triple: self.config.target_triple.clone(),
            optimization_level: self.config.optimization_level,
        };

        let linker = Linker::new(linker_config);
        linker.link()?;
        println!("✓ Executable created: {:?}", self.config.output_file);

        println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        println!("✅ Compilation successful!");

        Ok(())
    }
}

// main.rs
fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        println!("Usage: astralc <input.astral> [options]");
        println!("\nOptions:");
        println!("  -o <output>        Output file (default: a.out)");
        println!("  --emit-llvm        Emit LLVM IR (.ll)");
        println!("  --emit-asm         Emit assembly (.s)");
        println!("  -O0, -O1, -O2, -O3 Optimization level");
        println!("  --no-std           Compile without standard library");
        println!("  --target <triple>  Target triple");
        std::process::exit(1);
    }

    let mut config = CompilerConfig::default();
    config.input_file = PathBuf::from(&args[1]);

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "-o" => {
                i += 1;
                config.output_file = PathBuf::from(&args[i]);
            }
            "--emit-llvm" => config.emit_llvm_ir = true,
            "--emit-asm" => config.emit_assembly = true,
            "-O0" => config.optimization_level = OptimizationLevel::O0,
            "-O1" => config.optimization_level = OptimizationLevel::O1,
            "-O2" => config.optimization_level = OptimizationLevel::O2,
            "-O3" => config.optimization_level = OptimizationLevel::O3,
            "--no-std" => config.is_no_std = true,
            "--target" => {
                i += 1;
                config.target_triple = args[i].clone();
            }
            _ => {
                eprintln!("Unknown option: {}", args[i]);
                std::process::exit(1);
            }
        }
        i += 1;
    }

    let compiler = Compiler::new(config);
    if let Err(e) = compiler.compile() {
        eprintln!("\n❌ Compilation failed:");
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
