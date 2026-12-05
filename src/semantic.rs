//! Analise semantica e geracao de codigo de tres enderecos (TAC).
//!
//! A traducao e dirigida pela sintaxe (SDT): depois que o LL(1) aceita o programa,
//! a arvore de derivacao e percorrida em profundidade. Cada no executa a acao
//! semantica da sua producao, usando atributos:
//!
//! - sintetizados: `addr` (onde o valor ficou) e `ty` (tipo) de E, T, F e COND;
//! - herdados: em `E' -> + T E'`, o lado esquerdo ja calculado desce como `inh`,
//!   o que preserva a associatividade a esquerda da gramatica fatorada.

use crate::grammar::EPSILON;
use crate::parser::TreeNode;
use crate::token::{Token, TokenKind};
use serde::Serialize;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Type {
    Int,
    Float,
    Char,
    /// Tipo de uma expressao que ja teve erro; evita mensagens em cascata.
    Error,
}

impl Type {
    fn from_keyword(keyword: &str) -> Self {
        match keyword {
            "int" => Type::Int,
            "float" => Type::Float,
            _ => Type::Char,
        }
    }

    /// Largura em bytes: int = 4, float = 8, char = 1.
    pub fn width(self) -> usize {
        match self {
            Type::Int => 4,
            Type::Float => 8,
            Type::Char => 1,
            Type::Error => 0,
        }
    }

    fn is_numeric(self) -> bool {
        matches!(self, Type::Int | Type::Float)
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Type::Int => "int",
            Type::Float => "float",
            Type::Char => "char",
            Type::Error => "erro",
        };
        f.write_str(name)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Symbol {
    pub lexeme: String,
    #[serde(rename = "type")]
    pub ty: Type,
    pub width: usize,
    pub offset: usize,
    pub line: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct SemanticError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

/// Instrucao de tres enderecos: no maximo um operador por linha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instr {
    /// x = y
    Copy { dst: String, src: String },
    /// x = y op z
    Binary {
        dst: String,
        left: String,
        op: String,
        right: String,
    },
    /// x = float(y)
    ToFloat { dst: String, src: String },
    /// if False x goto L
    IfFalse { cond: String, label: String },
    /// goto L
    Goto(String),
    /// L:
    Label(String),
}

impl fmt::Display for Instr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instr::Copy { dst, src } => write!(f, "{dst} = {src}"),
            Instr::Binary {
                dst,
                left,
                op,
                right,
            } => write!(f, "{dst} = {left} {op} {right}"),
            Instr::ToFloat { dst, src } => write!(f, "{dst} = float({src})"),
            Instr::IfFalse { cond, label } => write!(f, "if False {cond} goto {label}"),
            Instr::Goto(label) => write!(f, "goto {label}"),
            Instr::Label(label) => write!(f, "{label}:"),
        }
    }
}

/// Quadrupla (op, arg1, arg2, resultado). Campos vazios aparecem como "-".
#[derive(Debug, Clone, Serialize)]
pub struct Quad {
    pub op: String,
    pub arg1: String,
    pub arg2: String,
    pub result: String,
}

impl Instr {
    pub fn to_quad(&self) -> Quad {
        let quad = |op: &str, arg1: &str, arg2: &str, result: &str| Quad {
            op: op.into(),
            arg1: arg1.into(),
            arg2: arg2.into(),
            result: result.into(),
        };
        match self {
            Instr::Copy { dst, src } => quad("=", src, "-", dst),
            Instr::Binary {
                dst,
                left,
                op,
                right,
            } => quad(op, left, right, dst),
            Instr::ToFloat { dst, src } => quad("float", src, "-", dst),
            Instr::IfFalse { cond, label } => quad("ifFalse", cond, "-", label),
            Instr::Goto(label) => quad("goto", "-", "-", label),
            Instr::Label(label) => quad("label", "-", "-", label),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SemanticResult {
    pub symbols: Vec<Symbol>,
    pub errors: Vec<SemanticError>,
    /// Vazio quando ha erro semantico: o TAC so e emitido para programas validos.
    #[serde(skip)]
    pub code: Vec<Instr>,
}

impl SemanticResult {
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn tac_lines(&self) -> Vec<String> {
        self.code.iter().map(ToString::to_string).collect()
    }

    pub fn quads(&self) -> Vec<Quad> {
        self.code.iter().map(Instr::to_quad).collect()
    }
}

/// Atributos sintetizados de uma expressao: endereco do valor e tipo.
#[derive(Debug, Clone)]
struct Operand {
    addr: String,
    ty: Type,
}

impl Operand {
    fn error() -> Self {
        Self {
            addr: String::new(),
            ty: Type::Error,
        }
    }
}

pub struct Analyzer<'a> {
    tree: &'a [TreeNode],
    tokens: &'a [Token],
    symbols: Vec<Symbol>,
    offset: usize,
    errors: Vec<SemanticError>,
    code: Vec<Instr>,
    temps: usize,
    labels: usize,
}

impl<'a> Analyzer<'a> {
    /// Percorre a arvore aceita pelo LL(1) a partir da raiz PROG.
    pub fn analyze(tree: &'a [TreeNode], tokens: &'a [Token]) -> SemanticResult {
        let mut analyzer = Self {
            tree,
            tokens,
            symbols: Vec::new(),
            offset: 0, // offset inicializado em 0 no main
            errors: Vec::new(),
            code: Vec::new(),
            temps: 0,
            labels: 0,
        };
        if !tree.is_empty() {
            analyzer.prog(0);
        }
        let code = if analyzer.errors.is_empty() {
            analyzer.code
        } else {
            Vec::new()
        };
        SemanticResult {
            symbols: analyzer.symbols,
            errors: analyzer.errors,
            code,
        }
    }

    // ---------- navegacao na arvore ----------

    fn children(&self, node: usize) -> &'a [usize] {
        &self.tree[node].children
    }

    fn child(&self, node: usize, symbol: &str) -> usize {
        *self
            .children(node)
            .iter()
            .find(|&&c| self.tree[c].symbol == symbol)
            .unwrap_or_else(|| panic!("{} sem filho {symbol}", self.tree[node].symbol))
    }

    fn is_epsilon(&self, node: usize) -> bool {
        self.children(node)
            .first()
            .is_none_or(|&c| self.tree[c].symbol == EPSILON)
    }

    /// Token casado na folha terminal `node`.
    fn token(&self, node: usize) -> &'a Token {
        let index = self.tree[node]
            .token
            .expect("folha terminal sem token: a arvore so e analisada se o LL(1) aceitou");
        &self.tokens[index]
    }

    fn error(&mut self, token: &Token, message: String) {
        self.errors.push(SemanticError {
            line: token.line,
            column: token.column,
            message,
        });
    }

    fn new_temp(&mut self) -> String {
        self.temps += 1;
        format!("t{}", self.temps)
    }

    fn new_label(&mut self) -> String {
        self.labels += 1;
        format!("L{}", self.labels)
    }

    fn emit(&mut self, instr: Instr) {
        self.code.push(instr);
    }

    fn lookup(&self, lexeme: &str) -> Option<&Symbol> {
        self.symbols.iter().find(|s| s.lexeme == lexeme)
    }

    // ---------- comandos ----------

    /// PROG -> public class id { public static void id ( ) { CMDS } }
    fn prog(&mut self, node: usize) {
        let cmds = self.child(node, "CMDS");
        self.cmds(cmds);
    }

    /// CMDS -> CMD CMDS | ε
    fn cmds(&mut self, mut node: usize) {
        // Iterativo para nao aprofundar a recursao em listas longas de comandos.
        while !self.is_epsilon(node) {
            let [cmd, rest] = self.children(node) else {
                unreachable!("CMDS -> CMD CMDS")
            };
            self.cmd(*cmd);
            node = *rest;
        }
    }

    /// CMD -> DECL | ATRIB | IF_STMT | WHILE_STMT
    fn cmd(&mut self, node: usize) {
        let inner = self.children(node)[0];
        match self.tree[inner].symbol.as_str() {
            "DECL" => self.decl(inner),
            "ATRIB" => self.atrib(inner),
            "IF_STMT" => self.if_stmt(inner),
            "WHILE_STMT" => self.while_stmt(inner),
            other => unreachable!("CMD -> {other}"),
        }
    }

    /// DECL -> TIPO id ;
    /// { if id ja existe: erro de redeclaracao
    ///   senao: insere(id, TIPO.type, TIPO.width, offset); offset = offset + TIPO.width }
    fn decl(&mut self, node: usize) {
        let tipo = self.children(self.child(node, "TIPO"))[0];
        let ty = Type::from_keyword(&self.token(tipo).lexeme);
        let id = self.token(self.child(node, "id"));

        if let Some(previous) = self.lookup(&id.lexeme) {
            let message = format!(
                "redeclaração da variável '{}': já foi declarada como {} na linha {}",
                id.lexeme, previous.ty, previous.line
            );
            self.error(id, message);
            return;
        }
        self.symbols.push(Symbol {
            lexeme: id.lexeme.clone(),
            ty,
            width: ty.width(),
            offset: self.offset,
            line: id.line,
        });
        self.offset += ty.width();
    }

    /// ATRIB -> id = E ;
    /// { verifica id declarado; E e avaliado; aplica a regra de atribuicao:
    ///   tipos iguais ou float = int (com float(...)); demais combinacoes sao erro }
    fn atrib(&mut self, node: usize) {
        let id = self.token(self.child(node, "id"));
        let target = self.lookup(&id.lexeme).map(|s| s.ty);
        if target.is_none() {
            self.error(
                id,
                format!(
                    "variável '{}' não declarada (usada na atribuição)",
                    id.lexeme
                ),
            );
        }
        let value = self.expr(self.child(node, "E"));
        let Some(target) = target else { return };
        if value.ty == Type::Error {
            return;
        }

        match (target, value.ty) {
            (a, b) if a == b => self.emit(Instr::Copy {
                dst: id.lexeme.clone(),
                src: value.addr,
            }),
            (Type::Float, Type::Int) => {
                let converted = self.widen(value);
                self.emit(Instr::Copy {
                    dst: id.lexeme.clone(),
                    src: converted.addr,
                });
            }
            (Type::Int, Type::Float) => self.error(
                id,
                format!(
                    "estreitamento inválido: '{}' é int e não pode receber um valor float",
                    id.lexeme
                ),
            ),
            (target, source) => self.error(
                id,
                format!(
                    "atribuição incompatível: '{}' é {target} e não pode receber um valor {source}",
                    id.lexeme
                ),
            ),
        }
    }

    /// IF_STMT -> if ( COND ) { CMDS } SENAO
    /// SENAO   -> else { CMDS } | ε
    ///
    /// Com else:                      Sem else:
    ///   COND.code                      COND.code
    ///   if False COND.addr goto L1     if False COND.addr goto L1
    ///   CMDS1.code                     CMDS.code
    ///   goto L2                        L1:
    ///   L1:
    ///   CMDS2.code
    ///   L2:
    fn if_stmt(&mut self, node: usize) {
        let cond = self.cond(self.child(node, "COND"));
        let l_false = self.new_label();
        self.emit(Instr::IfFalse {
            cond: cond.addr,
            label: l_false.clone(),
        });
        self.cmds(self.child(node, "CMDS"));

        let senao = self.child(node, "SENAO");
        if self.is_epsilon(senao) {
            self.emit(Instr::Label(l_false));
        } else {
            let l_end = self.new_label();
            self.emit(Instr::Goto(l_end.clone()));
            self.emit(Instr::Label(l_false));
            self.cmds(self.child(senao, "CMDS"));
            self.emit(Instr::Label(l_end));
        }
    }

    /// Diferencial. WHILE_STMT -> while ( COND ) { CMDS }
    ///   L1:
    ///   COND.code
    ///   if False COND.addr goto L2
    ///   CMDS.code
    ///   goto L1
    ///   L2:
    fn while_stmt(&mut self, node: usize) {
        let l_begin = self.new_label();
        self.emit(Instr::Label(l_begin.clone()));
        let cond = self.cond(self.child(node, "COND"));
        let l_end = self.new_label();
        self.emit(Instr::IfFalse {
            cond: cond.addr,
            label: l_end.clone(),
        });
        self.cmds(self.child(node, "CMDS"));
        self.emit(Instr::Goto(l_begin));
        self.emit(Instr::Label(l_end));
    }

    /// COND -> E OP_REL E   { so int/float; float(...) no operando int se misturar }
    fn cond(&mut self, node: usize) -> Operand {
        let [left, op, right] = self.children(node) else {
            unreachable!("COND -> E OP_REL E")
        };
        let op_token = self.token(self.children(*op)[0]);
        let left = self.expr(*left);
        let right = self.expr(*right);
        self.binary(op_token, left, right, true)
    }

    // ---------- expressoes ----------

    /// E -> T E'   { E'.inh = T.addr ; E.addr = E'.syn }
    fn expr(&mut self, node: usize) -> Operand {
        let [t, e_prime] = self.children(node) else {
            unreachable!("E -> T E'")
        };
        let left = self.term(*t);
        self.expr_tail(*e_prime, left)
    }

    /// E' -> + T E1' { E1'.inh = novo temp com E'.inh + T.addr } | - T E' | ε { E'.syn = E'.inh }
    fn expr_tail(&mut self, mut node: usize, mut inherited: Operand) -> Operand {
        while !self.is_epsilon(node) {
            let [op, t, rest] = self.children(node) else {
                unreachable!("E' -> op T E'")
            };
            let op_token = self.token(*op);
            let right = self.term(*t);
            inherited = self.binary(op_token, inherited, right, false);
            node = *rest;
        }
        inherited
    }

    /// T -> F T'   { T'.inh = F.addr ; T.addr = T'.syn }
    fn term(&mut self, node: usize) -> Operand {
        let [f, t_prime] = self.children(node) else {
            unreachable!("T -> F T'")
        };
        let left = self.factor(*f);
        self.term_tail(*t_prime, left)
    }

    /// T' -> * F T1' | / F T1' | ε
    fn term_tail(&mut self, mut node: usize, mut inherited: Operand) -> Operand {
        while !self.is_epsilon(node) {
            let [op, f, rest] = self.children(node) else {
                unreachable!("T' -> op F T'")
            };
            let op_token = self.token(*op);
            let right = self.factor(*f);
            inherited = self.binary(op_token, inherited, right, false);
            node = *rest;
        }
        inherited
    }

    /// F -> ( E ) | id | num | char_lit
    fn factor(&mut self, node: usize) -> Operand {
        let children = self.children(node);
        let first = children[0];
        match self.tree[first].symbol.as_str() {
            "(" => self.expr(children[1]),
            "id" => {
                let id = self.token(first);
                match self.lookup(&id.lexeme) {
                    Some(symbol) => Operand {
                        addr: symbol.lexeme.clone(),
                        ty: symbol.ty,
                    },
                    None => {
                        self.error(id, format!("variável '{}' não declarada", id.lexeme));
                        Operand::error()
                    }
                }
            }
            "num" => {
                let num = self.token(first);
                Operand {
                    addr: num.lexeme.clone(),
                    ty: if num.kind == TokenKind::Float {
                        Type::Float
                    } else {
                        Type::Int
                    },
                }
            }
            "char_lit" => Operand {
                addr: self.token(first).lexeme.clone(),
                ty: Type::Char,
            },
            other => unreachable!("F -> {other}"),
        }
    }

    /// Operacao binaria aritmetica ou relacional.
    /// Aceita apenas int e float; int op int = int; com float, o operando int
    /// recebe float(...) e o resultado e float. Relacionais geram um valor logico (int).
    fn binary(&mut self, op: &Token, left: Operand, right: Operand, relational: bool) -> Operand {
        if left.ty == Type::Error || right.ty == Type::Error {
            return Operand::error();
        }
        for side in [&left, &right] {
            if !side.ty.is_numeric() {
                let kind = if relational {
                    "relacional"
                } else {
                    "aritmético"
                };
                self.error(
                    op,
                    format!(
                        "operador {kind} '{}' não aceita operando do tipo {} ('{}')",
                        op.lexeme, side.ty, side.addr
                    ),
                );
                return Operand::error();
            }
        }

        let (left, right, ty) = match (left.ty, right.ty) {
            (Type::Int, Type::Int) => (left, right, Type::Int),
            (Type::Int, _) => (self.widen(left), right, Type::Float),
            (_, Type::Int) => {
                let right = self.widen(right);
                (left, right, Type::Float)
            }
            _ => (left, right, Type::Float),
        };
        let dst = self.new_temp();
        self.emit(Instr::Binary {
            dst: dst.clone(),
            left: left.addr,
            op: op.lexeme.clone(),
            right: right.addr,
        });
        Operand {
            addr: dst,
            // Relacionais produzem um valor logico; o tipo aritmetico nao importa mais.
            ty: if relational { Type::Int } else { ty },
        }
    }

    /// Coercao de alargamento: t = float(x).
    fn widen(&mut self, operand: Operand) -> Operand {
        let dst = self.new_temp();
        self.emit(Instr::ToFloat {
            dst: dst.clone(),
            src: operand.addr,
        });
        Operand {
            addr: dst,
            ty: Type::Float,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grammar::Grammar;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn compile(body: &str) -> SemanticResult {
        let source = format!("public class T {{ public static void main() {{ {body} }} }}");
        let grammar = Grammar::java_subset().unwrap();
        let tokens = Lexer::analyze(&source);
        let parsed = Parser::new(&grammar).parse(&tokens);
        assert!(parsed.accepted, "{:?}", parsed.errors);
        Analyzer::analyze(&parsed.tree, &tokens)
    }

    fn messages(result: &SemanticResult) -> Vec<&str> {
        result.errors.iter().map(|e| e.message.as_str()).collect()
    }

    #[test]
    fn exemplo1_gera_tabela_e_tac_do_enunciado() {
        let result = compile(
            "int a; int b; float resultado; a = 10; b = (a + 5) * 2;
             if (b > 20) { resultado = b / 2.5; } else { resultado = a - 1; }",
        );
        assert!(result.ok(), "{:?}", result.errors);
        let table: Vec<_> = result
            .symbols
            .iter()
            .map(|s| (s.lexeme.as_str(), s.ty, s.width, s.offset))
            .collect();
        assert_eq!(
            table,
            [
                ("a", Type::Int, 4, 0),
                ("b", Type::Int, 4, 4),
                ("resultado", Type::Float, 8, 8)
            ]
        );
        assert_eq!(
            result.tac_lines(),
            [
                "a = 10",
                "t1 = a + 5",
                "t2 = t1 * 2",
                "b = t2",
                "t3 = b > 20",
                "if False t3 goto L1",
                "t4 = float(b)",
                "t5 = t4 / 2.5",
                "resultado = t5",
                "goto L2",
                "L1:",
                "t6 = a - 1",
                "t7 = float(t6)",
                "resultado = t7",
                "L2:",
            ]
        );
    }

    #[test]
    fn exemplo2_aponta_redeclaracao_e_variavel_nao_declarada() {
        let result = compile("int a; float a; a = b + 10;");
        let errors = messages(&result);
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors[0].contains("redeclaração da variável 'a'"));
        assert!(errors[1].contains("variável 'b' não declarada"));
        assert!(result.code.is_empty());
        assert_eq!(result.symbols.len(), 1);
    }

    #[test]
    fn exemplo3_aponta_estreitamento_e_atribuicao_incompativel() {
        let result = compile("int x; char y; x = 10.5; y = 2 * x;");
        let errors = messages(&result);
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors[0].contains("estreitamento inválido"));
        assert!(errors[1].contains("'y' é char e não pode receber um valor int"));
        assert!(result.code.is_empty());
    }

    #[test]
    fn char_em_expressao_e_erro() {
        let result = compile("char c; int x; c = 'a'; x = c + 1;");
        assert!(messages(&result)[0].contains("não aceita operando do tipo char"));
    }

    #[test]
    fn char_em_condicao_e_erro() {
        let result = compile("char c; c = 'a'; if (c == 'b') { c = 'z'; }");
        assert!(messages(&result)[0].contains("operador relacional '=='"));
    }

    #[test]
    fn atribuicao_char_valida_e_offsets_acumulam() {
        let result = compile("char c; float f; int i; c = 'x'; f = 1; i = 2;");
        assert!(result.ok(), "{:?}", result.errors);
        let offsets: Vec<_> = result.symbols.iter().map(|s| s.offset).collect();
        assert_eq!(offsets, [0, 1, 9]);
        assert_eq!(
            result.tac_lines(),
            ["c = 'x'", "t1 = float(1)", "f = t1", "i = 2"]
        );
    }

    #[test]
    fn if_sem_else_usa_um_rotulo() {
        let result = compile("int a; a = 1; if (a < 2) { a = 3; }");
        assert_eq!(
            result.tac_lines(),
            ["a = 1", "t1 = a < 2", "if False t1 goto L1", "a = 3", "L1:"]
        );
    }

    #[test]
    fn while_gera_laco_com_dois_rotulos() {
        let result = compile("int i; i = 0; while (i < 10) { i = i + 1; }");
        assert_eq!(
            result.tac_lines(),
            [
                "i = 0",
                "L1:",
                "t1 = i < 10",
                "if False t1 goto L2",
                "t2 = i + 1",
                "i = t2",
                "goto L1",
                "L2:",
            ]
        );
    }

    #[test]
    fn precedencia_e_associatividade_a_esquerda() {
        let result = compile("int a; a = 10 - 4 - 3 * 2;");
        assert_eq!(
            result.tac_lines(),
            ["t1 = 10 - 4", "t2 = 3 * 2", "t3 = t1 - t2", "a = t3"]
        );
    }

    #[test]
    fn condicao_mista_converte_o_lado_inteiro() {
        let result = compile("int a; float f; a = 1; f = 2.5; if (a > f) { a = 0; }");
        assert_eq!(
            result.tac_lines()[2..5],
            ["t1 = float(a)", "t2 = t1 > f", "if False t2 goto L1"]
        );
    }

    #[test]
    fn quadruplas_espelham_o_tac() {
        let result = compile("int a; float f; a = 1; f = a * 2.0;");
        let quads: Vec<_> = result
            .quads()
            .into_iter()
            .map(|q| (q.op, q.arg1, q.arg2, q.result))
            .collect();
        assert_eq!(
            quads,
            [
                ("=".into(), "1".into(), "-".into(), "a".into()),
                ("float".into(), "a".into(), "-".into(), "t1".into()),
                ("*".into(), "t1".into(), "2.0".into(), "t2".into()),
                ("=".into(), "t2".into(), "-".into(), "f".into()),
            ]
        );
    }
}
