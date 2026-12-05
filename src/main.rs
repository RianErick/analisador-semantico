mod grammar;
mod lexer;
mod parser;
mod semantic;
mod token;
mod web;

use grammar::{Grammar, EPSILON};
use lexer::Lexer;
use parser::Parser;
use semantic::{Analyzer, SemanticResult};
use std::{env, fs, process};
use token::{Token, TokenKind};

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
        return;
    }
    if args.is_empty()
        || args
            .iter()
            .any(|a| a == "--ui" || a == "--web" || a.starts_with("--addr="))
    {
        let addr = args
            .iter()
            .find_map(|a| a.strip_prefix("--addr="))
            .unwrap_or("127.0.0.1:3005");
        web::serve(addr).await;
        return;
    }
    let flag = |name: &str| args.iter().any(|a| a == name);
    let path = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .unwrap_or_else(|| {
            eprintln!("erro: informe um arquivo .java");
            process::exit(2)
        });
    let source = fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("erro ao ler {path}: {e}");
        process::exit(2)
    });
    let grammar = Grammar::java_subset().unwrap_or_else(|e| {
        eprintln!("gramática inválida: {e}");
        process::exit(2)
    });

    println!("=== COMPILADOR: ANÁLISE SEMÂNTICA E CÓDIGO DE TRÊS ENDEREÇOS ===");
    println!("Arquivo: {path}\n");

    // Fase 1: léxico
    let tokens = Lexer::analyze(&source);
    if flag("--tokens") {
        print_tokens(&tokens);
    }
    if flag("--grammar") {
        print_grammar(&grammar);
    }

    // Fase 2: sintático LL(1)
    let parsed = Parser::new(&grammar).parse(&tokens);
    if flag("--trace") {
        print_trace(&parsed.trace);
    }
    if flag("--tree") && parsed.accepted {
        println!(
            "=== ÁRVORE DE DERIVAÇÃO (PRÉ-ORDEM) ===\n{}",
            parsed.preorder_tree()
        );
    }
    let lexical_errors = tokens.iter().filter(|t| t.kind == TokenKind::Error).count();
    println!("[1] ANÁLISE LÉXICA E SINTÁTICA (LL(1))");
    if !parsed.accepted {
        println!(
            "    REJEITADO - {} erro(s), {lexical_errors} deles léxico(s):",
            parsed.errors.len()
        );
        for error in &parsed.errors {
            let invalid = tokens.iter().find(|t| {
                t.kind == TokenKind::Error && t.line == error.line && t.column == error.column
            });
            let (kind, message) = match invalid {
                Some(t) => ("Léxico", format!("símbolo inválido '{}'", t.lexeme)),
                None => ("Sintático", error.message.clone()),
            };
            println!(
                "    linha {}, coluna {}: Erro {kind}: {message}",
                error.line, error.column
            );
        }
        println!("\nAnálise semântica não executada e TAC não gerado: corrija os erros acima.");
        process::exit(1);
    }
    println!(
        "    OK - {} tokens, {} passos na pilha, programa aceito.\n",
        tokens.len(),
        parsed.trace.len()
    );

    // Fase 3: semântica + geração de código (SDT na árvore)
    let result = Analyzer::analyze(&parsed.tree, &tokens);
    print_symbols(&result);
    print_verdict(&result);
    if !result.ok() {
        println!(
            "\n[4] CÓDIGO DE TRÊS ENDEREÇOS\n    Não gerado: o programa possui erros semânticos."
        );
        process::exit(1);
    }
    println!("\n[4] CÓDIGO DE TRÊS ENDEREÇOS (TAC)");
    for line in result.tac_lines() {
        let indent = if line.ends_with(':') {
            "    "
        } else {
            "        "
        };
        println!("{indent}{line}");
    }
    println!("\n[5] QUÁDRUPLAS (diferencial)");
    println!(
        "    {:<4} {:<9} {:<12} {:<12} resultado",
        "#", "op", "arg1", "arg2"
    );
    for (i, q) in result.quads().iter().enumerate() {
        println!(
            "    {:<4} {:<9} {:<12} {:<12} {}",
            format!("({i})"),
            q.op,
            q.arg1,
            q.arg2,
            q.result
        );
    }
}

fn print_symbols(result: &SemanticResult) {
    println!("[2] TABELA DE SÍMBOLOS");
    println!(
        "    {:<14} {:<7} {:>12} {:>16}",
        "lexema", "tipo", "width (B)", "offset"
    );
    println!("    {}", "-".repeat(52));
    for s in &result.symbols {
        println!(
            "    {:<14} {:<7} {:>12} {:>16}",
            s.lexeme,
            s.ty.to_string(),
            s.width,
            s.offset
        );
    }
    if result.symbols.is_empty() {
        println!("    (nenhuma variável declarada)");
    }
    let total: usize = result.symbols.iter().map(|s| s.width).sum();
    println!("    memória total reservada: {total} bytes\n");
}

fn print_verdict(result: &SemanticResult) {
    println!("[3] VEREDITO DA ANÁLISE SEMÂNTICA");
    if result.ok() {
        println!("    APROVADO - nenhum erro semântico encontrado.");
        return;
    }
    println!(
        "    REPROVADO - {} erro(s) semântico(s):",
        result.errors.len()
    );
    for e in &result.errors {
        println!(
            "    linha {}, coluna {}: Erro Semântico: {}",
            e.line, e.column, e.message
        );
    }
}

fn print_tokens(tokens: &[Token]) {
    println!("=== TOKENS PRODUZIDOS PELO LÉXICO ===");
    println!(
        "{:<5} {:<14} {:<18} {:<10} POSIÇÃO",
        "#", "TIPO", "LEXEMA", "TERMINAL"
    );
    for (i, token) in tokens.iter().enumerate() {
        println!(
            "{:<5} {:<14} {:<18} {:<10} {}:{}",
            i + 1,
            format!("{:?}", token.kind),
            token.lexeme,
            token.terminal(),
            token.line,
            token.column
        );
    }
    println!();
}

fn print_trace(trace: &[parser::TraceStep]) {
    println!("=== TRACE DA PILHA LL(1) ===");
    println!(
        "{:<5} | {:<42} | {:<52} | AÇÃO",
        "PASSO", "PILHA (topo à direita)", "ENTRADA"
    );
    println!("{}", "-".repeat(150));
    for (i, step) in trace.iter().enumerate() {
        println!(
            "{:<5} | {:<42} | {:<52} | {}",
            i + 1,
            truncate(&step.stack, 42),
            truncate(&step.input, 52),
            step.action
        );
    }
    println!();
}

fn print_grammar(g: &Grammar) {
    println!("=== PRODUÇÕES ===");
    for (i, p) in g.productions.iter().enumerate() {
        println!("P{:02}: {} -> {}", i + 1, p.left, p.right.join(" "));
    }
    println!("\n=== TABELA PREDITIVA M (somente células preenchidas) ===");
    for nt in &g.nonterminals {
        for terminal in &g.terminals {
            if let Some(&index) = g.table.get(&(nt.clone(), terminal.clone())) {
                let p = &g.productions[index];
                let right = if p.right == [EPSILON] {
                    EPSILON.into()
                } else {
                    p.right.join(" ")
                };
                println!(
                    "M[{:<10}, {:<8}] = P{:02}: {} -> {}",
                    nt,
                    terminal,
                    index + 1,
                    p.left,
                    right
                );
            }
        }
    }
    println!();
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.into()
    } else {
        format!("{}...", text.chars().take(max - 3).collect::<String>())
    }
}

fn help() {
    println!(
        "Analisador semântico e gerador de código de três endereços (Trabalho 3)

Uso:
  cargo run                                  abre a interface web (http://127.0.0.1:3005)
  cargo run -- --addr=127.0.0.1:8080         interface web em outro endereço
  cargo run -- <arquivo.java> [opções]       compila pelo terminal

Opções da CLI:
  --tokens     mostra os tokens do léxico
  --grammar    mostra as produções e a Tabela M
  --trace      mostra o trace da pilha LL(1)
  --tree       mostra a árvore de derivação usada pela SDT
  -h, --help   mostra esta ajuda"
    );
}
