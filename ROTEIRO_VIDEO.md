# Roteiro do vídeo · Trabalho 3 (cerca de 15 minutos)

O enunciado pede de 10 a 20 minutos, com nome do(s) aluno(s) no início, explicação teórica (SDT, regras semânticas
e TAC), explicação do código e execução dos 3 exemplos. Este roteiro dá cerca de 15 minutos em ritmo de fala normal.
Não precisa ler palavra por palavra.

## Antes de gravar

- [ ] Abrir o projeto no VS Code com fonte grande (Ctrl + `+` duas ou três vezes).
- [ ] Deixar um terminal na raiz do projeto e rodar `cargo build` uma vez, para a compilação não aparecer no vídeo.
- [ ] Rodar `clear` no terminal.
- [ ] Deixar abertos, em abas: `README.md`, `src/grammar.rs`, `src/parser.rs`, `src/semantic.rs` e os três
      arquivos de `exemplos/`.
- [ ] Se o trabalho for em dupla, colocar o nome da dupla na fala de abertura.

---

## 1. Identificação · 0:00 a 0:40

**Tela:** `README.md` aberto no título.

> "Olá, meu nome é Rian Erick, e este é o Trabalho 3 de Compiladores: um analisador semântico e um gerador de
> código intermediário, em código de três endereços. Ele continua os trabalhos anteriores: o analisador léxico do
> Trabalho 1 e o sintático LL(1) do Trabalho 2. Tudo foi feito à mão, em Rust, sem gerador automático."

## 2. Visão geral do compilador · 0:40 a 1:40

**Tela:** ainda o README, na lista de saídas.

> "O programa recebe um arquivo .java e passa por quatro fases. Primeiro o léxico transforma o texto em tokens. Depois
> o analisador LL(1) verifica a sintaxe com a pilha e a tabela preditiva e, enquanto expande a pilha, monta a árvore
> de derivação. Se houver erro léxico ou sintático, o processo para ali.
>
> Se o programa for aceito, entra a parte nova: a análise semântica. Ela percorre a árvore, monta a tabela de
> símbolos, confere escopo e tipos e, ao mesmo tempo, gera o código de três endereços. Ao final, o programa mostra a
> tabela de símbolos, o veredito semântico e, só se não houver nenhum erro, o TAC. Como diferencial, implementei o
> comando while e a saída também em quádruplas."

## 3. Teoria: Tradução Dirigida pela Sintaxe · 1:40 a 3:30

**Tela:** README, seção "Como a SDT foi feita".

> "A Tradução Dirigida pela Sintaxe associa ações semânticas às produções da gramática. Cada símbolo pode ter
> atributos. Atributos **sintetizados** sobem dos filhos para o pai: por exemplo, o F calcula o endereço e o tipo de
> um fator, e esse valor sobe para T e depois para E. Atributos **herdados** descem do pai ou de um irmão à esquerda.
>
> O enunciado permite duas formas: ações na pilha LL(1) ou caminhamento na árvore sintática. Eu usei o caminhamento:
> o parser constrói a árvore e, depois do aceite, uma função para cada não-terminal executa a ação semântica da sua
> produção.
>
> Um ponto importante é a gramática fatorada. Como ela não tem recursão à esquerda, uma expressão como 'a menos b
> menos c' vira E, T e E linha. Para manter a associatividade à esquerda, o resultado parcial desce como atributo
> herdado para o próximo E linha. Na regra E produz T E linha, o E linha herda o endereço de T. Na regra E linha produz
> mais T E linha, é criado um temporário com o herdado mais o novo T, e esse temporário é herdado pelo próximo E linha.
> Quando chega no épsilon, o herdado vira o valor sintetizado."

## 4. Teoria: regras semânticas · 3:30 a 5:00

**Tela:** README, tabela "Regras de tipos".

> "As regras semânticas são duas. A primeira é declaração e endereçamento. O offset começa em zero no main. Cada
> declaração válida entra na tabela de símbolos com o tipo, a largura e o offset atual, e o offset avança pela
> largura: int ocupa 4 bytes, float 8 e char 1. Declarar a mesma variável duas vezes é erro de redeclaração, e usar
> uma variável que não foi declarada também é erro.
>
> A segunda é a verificação de tipos. Expressões aritméticas e condições só aceitam int e float. Int com int dá int.
> Se um dos lados for float, o resultado é float e o lado inteiro recebe uma coerção implícita, float de x. Char em
> conta ou comparação é erro. Na atribuição, valem tipos iguais e o alargamento float recebe int, que também gera
> float(...). O estreitamento, int recebendo float, e combinações incompatíveis, como char recebendo int, são erro."

## 5. Teoria: código de três endereços · 5:00 a 6:15

**Tela:** README, saída do Exemplo 1.

> "O código de três endereços tem no máximo um operador por instrução, com até três endereços: dois operandos e um
> destino. Cada resultado intermediário vai para um temporário sequencial, t1, t2, e assim por diante, respeitando
> precedência e parênteses. Coerções aparecem explicitamente, como t4 igual a float de b.
>
> Para o if, usamos rótulos e saltos. A condição é calculada em um temporário. 'If False t3 goto L1' pula para L1
> quando a condição é falsa. No fim do bloco do then vem 'goto L2', para não executar o else. L1 marca o início do
> else, e L2 o fim do if.
>
> As quádruplas representam o mesmo código como uma tabela com quatro campos: operador, argumento 1, argumento 2 e
> resultado."

## 6. O código · 6:15 a 11:00

### 6.1 Gramática e léxico · 6:15 a 7:00

**Tela:** `src/grammar.rs`, linhas 36, 45 e 63.

> "A gramática é a do Trabalho 2 com o char_lit em F, como pede o enunciado. Como diferencial, entrou a produção
> WHILE_STMT. FIRST, FOLLOW e a tabela M continuam sendo calculados automaticamente, e o programa acusaria conflito
> se a gramática deixasse de ser LL(1)."

**Tela:** `src/lexer.rs`, função `char_literal`.

> "No léxico, acrescentei o literal de caractere, entre aspas simples, e a palavra-chave while. Um literal mal
> fechado, como 'ab', vira erro léxico."

### 6.2 Árvore no parser · 7:00 a 7:30

**Tela:** `src/parser.rs`, struct `TreeNode` e a linha 130.

> "No parser, cada nó da árvore agora guarda o índice do token casado. É assim que a análise semântica sabe o
> lexema, a linha e a coluna de cada identificador, para mostrar erros precisos."

### 6.3 `semantic.rs` · 7:30 a 11:00

**Tela:** `src/semantic.rs`. Role junto com a fala.

**Linha 19, `Type` e `width`:**

> "Aqui estão os tipos e as larguras: int 4, float 8, char 1. O tipo Error marca uma expressão que já teve erro, para
> não gerar mensagens em cascata."

**Linha 82, `Instr`:**

> "Cada instrução de três endereços é um caso deste enum: cópia, operação binária, conversão para float, if False,
> goto e rótulo. A mesma instrução sabe se imprimir como TAC e se converter em quádrupla."

**Linha 205, `analyze`:**

> "A análise começa na raiz PROG, com offset zero. Repare no final: o código só é devolvido se a lista de erros
> estiver vazia. É isso que garante que o TAC só sai para programas sem erro."

**Linha 320, `decl`:**

> "Esta é a ação de DECL produz TIPO id ponto e vírgula. Se o id já está na tabela, registra a redeclaração. Senão,
> insere com o offset atual e soma a largura."

**Linha 346, `atrib`:**

> "Na atribuição, primeiro confiro se o id foi declarado e avalio a expressão. Depois aplico a regra: tipos iguais,
> cópia direta; float recebendo int, gera float(...) antes; int recebendo float, estreitamento; o resto,
> incompatível."

**Linhas 460 a 506, `expr`, `expr_tail`, `term`, `factor`:**

> "Aqui está o atributo herdado na prática. expr calcula o T e passa o resultado como 'inherited' para expr_tail, que
> é o E linha. A cada mais ou menos, o resultado parcial vira o lado esquerdo da próxima operação. T e T linha seguem
> o mesmo padrão para multiplicação e divisão, que ficam mais fundo na árvore e por isso são calculadas antes: é daí
> que vem a precedência. O factor trata parênteses, identificadores, consultando a tabela de símbolos, números e
> char."

**Linha 546, `binary` e `widen`:**

> "Esta função aplica as regras de tipo. Se algum operando é char, gera erro. Se os tipos se misturam, chama widen no
> lado inteiro, que emite t igual a float de x. Depois cria o temporário do resultado."

**Linhas 404 e 432, `if_stmt` e `while_stmt`:**

> "No if, calculo a condição, crio o rótulo L1 e emito o if False. Com else, crio L2, emito o goto L2, o rótulo L1, o
> bloco do else e o L2. Sem else, basta o L1. No while, o primeiro rótulo marca o início do teste, o if False sai do
> laço e o goto no fim volta para o teste."

## 7. Execução · 11:00 a 15:00

### Exemplo 1 · 11:00 a 12:45

**Tela:** mostrar `exemplos/Exemplo1_SucessoTAC.java` e depois o terminal.

```bash
cargo run -- exemplos/Exemplo1_SucessoTAC.java
```

> "Primeiro, o léxico e o sintático aceitam o programa. Na tabela de símbolos, a está no offset 0, b no 4, porque a
> ocupa 4 bytes, e resultado no 8, com 8 bytes por ser float. O veredito é aprovado.
>
> No TAC: 'a igual a 10' é uma cópia direta. Em b igual a parêntese a mais 5, vezes 2, o parêntese é calculado
> primeiro em t1, e t2 faz a multiplicação. A condição b maior que 20 vai para t3, e o if False pula para L1. No then,
> b é int e 2.5 é float, então aparece t4 igual a float de b antes da divisão. Depois vem o goto L2. No else, a menos
> 1 é int, mas resultado é float: por isso t7 igual a float de t6 antes da atribuição. É exatamente o TAC do
> enunciado. Por fim, as mesmas instruções em quádruplas."

### Exemplo 2 · 12:45 a 13:40

```bash
clear
cargo run -- exemplos/Exemplo2_ErroEscopo.java
```

> "Aqui a sintaxe está correta, mas a semântica não. A linha 4 declara a de novo, agora como float: redeclaração. A
> tabela de símbolos mantém só a primeira declaração, como int. Na linha 5, b nunca foi declarada. O veredito é
> reprovado, com linha e coluna de cada erro, e o TAC não é gerado."

### Exemplo 3 · 13:40 a 14:30

```bash
clear
cargo run -- exemplos/Exemplo3_ErroTipos.java
```

> "Agora os erros são de tipo. x é int e recebe 10.5, que é float: isso é estreitamento, não é permitido. Na linha 7,
> 2 vezes x é int, mas y é char: atribuição incompatível. A tabela mostra x no offset 0 e y no 4, com 1 byte. De novo,
> sem TAC."

### Diferencial · 14:30 a 15:20

```bash
clear
cargo run -- exemplos/Exemplo4_WhileChar.java
```

> "Como diferencial, este exemplo usa while, char e uma comparação entre float e int. O while gera L1 no início do
> teste, o if False para L2 e o goto L1 no fim do corpo. Em 'soma maior que 10', soma é float, então o 10 vira float
> antes da comparação. E aqui estão as quádruplas."

**Opcional (30 s):** rodar `cargo run`, abrir http://127.0.0.1:3005 e clicar nos exemplos para mostrar as abas
Tabela de Símbolos, Veredito semântico, TAC e Quádruplas.

## 8. Testes e encerramento · 15:20 a 16:00

```bash
clear
cargo test
```

> "Os testes automatizados conferem, entre outras coisas, que o Exemplo 1 gera exatamente o TAC do enunciado e que
> os Exemplos 2 e 3 trazem os erros esperados. São 21 testes passando.
>
> Resumindo: o compilador valida léxico e sintaxe, faz a análise semântica por tradução dirigida pela sintaxe,
> monta a tabela de símbolos com tipo, largura e offset, verifica escopo e tipos com coerção e gera código de três
> endereços com temporários e rótulos, além do while e das quádruplas. Obrigado."

---

## Depois de gravar

- Publicar no YouTube (pode ser como "Não listado") e colocar o link no Classroom.
- Enviar o código-fonte: link do repositório ou o `.zip` sem a pasta `target/`.
