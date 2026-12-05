// Diferencial: while, char_lit e coercao em condicao
public class TesteWhile {
    public static void main() {
        int i;
        float soma;
        char status;

        i = 0;
        soma = 0;
        status = 'A';

        while (i < 5) {
            soma = soma + i * 1.5;
            i = i + 1;
        }

        if (soma > 10) {
            status = 'B';
        }
    }
}
