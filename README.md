# Trabalho 3 · Analisador Semântico e Gerador de Código Intermediário (Rust)

Continuação dos Trabalhos 1 (léxico) e 2 (sintático LL(1)). O compilador recebe um arquivo `.java`, faz as
análises léxica e sintática e, por **Tradução Dirigida pela Sintaxe (SDT)** sobre a árvore de derivação do LL(1),
produz:

1. a **Tabela de Símbolos** com lexema, tipo, largura (width, em bytes) e endereço relativo (offset);
2. o **veredito da análise semântica**, com a lista de erros, linha e coluna;
3. o **Código de Três Endereços (TAC)**, emitido só se não houver erro léxico, sintático ou semântico;
4. **diferenciais:** comando `while` e o TAC também em **Quádruplas**.

Tudo foi escrito à mão, sem geradores de analisador (Yacc, Bison, ANTLR etc.).

![TAC do Exemplo 1 na interface web](docs/ui-tac.png)

## Como executar

Pré-requisito: Rust instalado pelo [rustup](https://rustup.rs/) (`cargo --version`).

```bash
cargo test                                          # 21 testes
cargo run -- exemplos/Exemplo1_SucessoTAC.java      # compila pelo terminal
cargo run                                           # interface web em http://127.0.0.1:3005
```

Opções da linha de comando:

| Opção | Mostra |
|---|---|
| `--tokens` | tokens produzidos pelo léxico |
| `--grammar` | produções e células preenchidas da Tabela M |
| `--trace` | trace da pilha LL(1) |
| `--tree` | árvore de derivação percorrida pela SDT |

Programas rejeitados terminam com código de saída `1`.

## Exemplos

| Arquivo | O que demonstra | Resultado |
|---|---|---|
| `Exemplo1_SucessoTAC.java` | offsets, coerção `float(...)` e rótulos de if-else | aprovado, TAC idêntico ao do enunciado |
| `Exemplo2_ErroEscopo.java` | redeclaração de `a` e uso de `b` não declarada | reprovado, sem TAC |
| `Exemplo3_ErroTipos.java` | `int = float` (estreitamento) e `char = int` | reprovado, sem TAC |
| `Exemplo4_WhileChar.java` | diferencial: `while`, `char_lit` e coerção na condição | aprovado, TAC e quádruplas |
| `Exemplo5_ErroChar.java` | `char` em expressão aritmética e em condição | reprovado, sem TAC |

Saída do Exemplo 1:

```text
[2] TABELA DE SÍMBOLOS
    lexema         tipo       width (B)           offset
    a              int                4                0
    b              int                4                4
    resultado      float              8                8

[3] VEREDITO DA ANÁLISE SEMÂNTICA
    APROVADO - nenhum erro semântico encontrado.

[4] CÓDIGO DE TRÊS ENDEREÇOS (TAC)
        a = 10
        t1 = a + 5
        t2 = t1 * 2
        b = t2
        t3 = b > 20
        if False t3 goto L1
        t4 = float(b)
        t5 = t4 / 2.5
        resultado = t5
        goto L2
    L1:
        t6 = a - 1
        t7 = float(t6)
        resultado = t7
    L2:
```

## Gramática

É a gramática LL(1) do Trabalho 2 com `char_lit` em `F`, como pede o enunciado. O `while` entra como diferencial,
sem mudar as outras produções, e a tabela continua sem conflitos (o programa verifica isso ao construí-la).

```text
PROG       -> public class id { public static void id ( ) { CMDS } }
CMDS       -> CMD CMDS | ε
CMD        -> DECL | ATRIB | IF_STMT | WHILE_STMT
DECL       -> TIPO id ;
TIPO       -> int | float | char
ATRIB      -> id = E ;
IF_STMT    -> if ( COND ) { CMDS } SENAO
SENAO      -> else { CMDS } | ε
WHILE_STMT -> while ( COND ) { CMDS }            (diferencial)
COND       -> E OP_REL E
OP_REL     -> == | != | < | >
E  -> T E'      E' -> + T E' | - T E' | ε
T  -> F T'      T' -> * F T' | / F T' | ε
F  -> ( E ) | id | num | char_lit
```

## Como a SDT foi feita

O parser LL(1) do Trabalho 2 monta a árvore de derivação enquanto expande a pilha. Cada folha terminal guarda o
índice do token, com lexema, linha e coluna. Quando o programa é aceito, `semantic.rs` percorre essa árvore em
profundidade, e cada não-terminal tem uma função com a ação semântica da sua produção.

| Produção | Ação semântica |
|---|---|
| `DECL -> TIPO id ;` | se `id` já existe, erro de redeclaração; senão, insere `(id, tipo, width, offset)` e faz `offset += width` |
| `ATRIB -> id = E ;` | `id` precisa estar declarado; tipos iguais ou `float = int` (gera `float(...)`); o resto é erro |
| `E -> T E'` | `E'.inh = T.addr` (atributo **herdado**); `E.addr = E'.syn` (**sintetizado**) |
| `E' -> + T E'` | novo temporário `t = E'.inh + T.addr`, que vira o `inh` do próximo `E'` |
| `F -> id \| num \| char_lit` | `F.addr` é o lexema; o tipo vem da tabela de símbolos ou do token |
| `COND -> E OP_REL E` | só `int`/`float`; com tipos mistos, converte o lado `int`; gera `t = a op b` |
| `IF_STMT` | `if False COND goto L1`, bloco, `goto L2`, `L1:`, else, `L2:` |
| `WHILE_STMT` | `L1:`, condição, `if False ... goto L2`, bloco, `goto L1`, `L2:` |

Como a gramática fatorada não tem recursão à esquerda, a associatividade à esquerda de `a - b - c` vem do atributo
herdado: o resultado parcial desce para o próximo `E'`. Uma expressão com erro recebe o tipo `Error`, que não
gera novas mensagens; assim, `b` não declarada em `a = b + 10` produz um único erro.

### Regras de tipos

| Situação | Resultado |
|---|---|
| `int op int` | `int` |
| `int op float` ou `float op int` | `float`, com `t = float(x)` no operando `int` |
| `char` em `+ - * /` ou em `== != < >` | erro semântico |
| `int = int`, `float = float`, `char = char` | válido |
| `float = int` | válido, com `float(...)` |
| `int = float` | erro: estreitamento |
| `char = int`, `int = char`, `float = char`, `char = float` | erro: tipos incompatíveis |

Larguras: `int = 4`, `float = 8`, `char = 1`. O offset começa em 0 no `main`.

## Arquivos

| Arquivo | Papel |
|---|---|
| `src/token.rs` | tipos de token e conversão para terminais (`id`, `num`, `char_lit`, `$`) |
| `src/lexer.rs` | léxico manual; neste trabalho ganhou `char_lit` (`'a'`) e a palavra-chave `while` |
| `src/grammar.rs` | produções, FIRST, FOLLOW e Tabela M calculados automaticamente |
| `src/parser.rs` | LL(1) com pilha, trace, recuperação em modo pânico e **árvore de derivação** |
| `src/semantic.rs` | **Trabalho 3:** SDT, tabela de símbolos, tipos, coerções, TAC e quádruplas |
| `src/main.rs` | interface de terminal com as fases numeradas |
| `src/web.rs`, `static/index.html` | interface web com as abas de símbolos, veredito, TAC e quádruplas |
| `exemplos/` | os 3 exemplos do enunciado e 2 extras |
| `ROTEIRO_VIDEO.md` | roteiro da apresentação em vídeo |
