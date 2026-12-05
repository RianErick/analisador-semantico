// Caso extra: char em expressao aritmetica e em condicao
public class TesteErroChar {
    public static void main() {
        char c;
        int n;
        c = 'x';
        n = c + 1;
        if (c > 'a') {
            n = 0;
        }
    }
}
