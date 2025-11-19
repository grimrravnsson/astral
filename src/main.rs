// main.rs - Exemple d'utilisation du compilateur complet

use std::path::Path;

mod lexer;
mod ast;
mod parser;
mod codegen;

use lexer::Lexer;
use parser::Parser;
use codegen::CodeGenerator;
use inkwell::context::Context;

fn main() {
    // Code source A.S.T.R.A.L
    let source_code = r#"
        #![no_std]
        
        @inline
        fn calculate_force(mass: f64, accel: f64) -> f64 {
            return mass * accel;
        }
        
        fn fibonacci(n: i32) -> i32 {
            if n <= 1 {
                return n;
            }
            return fibonacci(n - 1) + fibonacci(n - 2);
        }
        
        struct Vector3 {
            x: f64,
            y: f64,
            z: f64,
        }
    "#;

    println!("=== A.S.T.R.A.L Compiler ===\n");
    println!("Source code:\n{}\n", source_code);

    // Phase 1: Analyse lexicale
    println!("Phase 1: Lexical Analysis...");
    let mut lexer = Lexer::new(source_code);
    let tokens = match lexer.tokenize() {
        Ok(t) => {
            println!("✓ {} tokens generated", t.len());
            t
        }
        Err(e) => {
            eprintln!("✗ Lexer error: {}", e);
            return;
        }
    };

    // Phase 2: Analyse syntaxique
    println!("\nPhase 2: Syntax Analysis...");
    let mut parser = Parser::new(tokens);
    let program = match parser.parse() {
        Ok(p) => {
            println!("✓ AST generated successfully");
            p
        }
        Err(e) => {
            eprintln!("✗ Parser error: {}", e);
            return;
        }
    };

    // Phase 3: Génération de code
    println!("\nPhase 3: Code Generation...");
    let context = Context::create();
    let mut codegen = CodeGenerator::new(&context, "astral_module");
    
    match codegen.generate(&program) {
        Ok(_) => println!("✓ LLVM IR generated successfully"),
        Err(e) => {
            eprintln!("✗ CodeGen error: {}", e);
            return;
        }
    }

    // Afficher le LLVM IR
    println!("\n=== LLVM IR Output ===\n");
    println!("{}", codegen.print_ir());

    // Générer l'assembleur
    println!("\n=== Generating Assembly ===");
    let asm_path = Path::new("output.asm");
    match codegen.compile_to_assembly("x86_64-unknown-linux-gnu", asm_path) {
        Ok(_) => println!("✓ Assembly written to {:?}", asm_path),
        Err(e) => eprintln!("✗ Assembly generation error: {}", e),
    }

    // Générer le fichier objet
    println!("\n=== Generating Object File ===");
    let obj_path = Path::new("output.o");
    match codegen.compile_to_object("x86_64-unknown-linux-gnu", obj_path) {
        Ok(_) => println!("✓ Object file written to {:?}", obj_path),
        Err(e) => eprintln!("✗ Object file generation error: {}", e),
    }

    println!("\n=== Compilation Complete ===");
}
