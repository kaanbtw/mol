"""Reference solutions and checked tests for C04 through C08."""
from __future__ import annotations

STOCK = r'''#ifndef FT_STOCK_STR_H
# define FT_STOCK_STR_H
typedef struct s_stock_str
{
	int size;
	char *str;
	char *copy;
} t_stock_str;
#endif
'''


def build_c04_to_c08(Ex, add_func, add_prog, H):
    build_c04(Ex, add_func, H)
    build_c05(Ex, add_func)
    build_c06(Ex, add_prog)
    return build_c07(Ex, add_func), build_c08(Ex, add_func) or None


def build_c04(Ex, add_func, H):
    ex = Ex("C04", "ex00", "ft_strlen", "Objects", [], ["ft_strlen.c"])
    ex.add_sources({"ft_strlen.c": H["strlen"]})
    add_func(ex, "len", r'''#include <stdio.h>
int ft_strlen(char *s);
int main(void){printf("%d\n%d\n", ft_strlen(""), ft_strlen("piscine"));return 0;}
''', b"0\n7\n")

    ex = Ex("C04", "ex01", "ft_putstr", "Objects", ["write"], ["ft_putstr.c"])
    ex.add_sources({"ft_putstr.c": H["putstr"]})
    add_func(ex, "ps", r'''void ft_putstr(char *s);
int main(void){ft_putstr("");ft_putstr("C04");return 0;}
''', b"C04")

    ex = Ex("C04", "ex02", "ft_putnbr", "Objects", ["write"], ["ft_putnbr.c"])
    ex.add_sources({"ft_putnbr.c": H["putnbr"]})
    add_func(ex, "nb", r'''#include <unistd.h>
void ft_putnbr(int n);
int main(void){
    ft_putnbr(0); write(1, "\n", 1);
    ft_putnbr(-2147483648); write(1, "\n", 1);
    ft_putnbr(2147483647); write(1, "\n", 1);
    return 0;
}
''', b"0\n-2147483648\n2147483647\n")

    ex = Ex("C04", "ex03", "ft_atoi", "Objects", [], ["ft_atoi.c"])
    ex.add_sources({"ft_atoi.c": r'''int ft_atoi(char *str)
{
    int i;
    int sign;
    long n;
    i = 0;
    sign = 1;
    n = 0;
    while (str[i] == ' ' || (str[i] >= 9 && str[i] <= 13))
        i++;
    if (str[i] == '+' || str[i] == '-')
    {
        if (str[i] == '-')
            sign = -1;
        i++;
    }
    while (str[i] >= '0' && str[i] <= '9')
    {
        n = n * 10 + (str[i] - '0');
        i++;
    }
    return ((int)(sign * n));
}
'''})
    add_func(ex, "atoi", r'''#include <stdio.h>
int ft_atoi(char *s);
int main(void){
    printf("%d\n", ft_atoi("  \t+42abc"));
    printf("%d\n", ft_atoi("++42"));
    printf("%d\n", ft_atoi("  -0012"));
    printf("%d\n", ft_atoi("-2147483648"));
    printf("%d\n", ft_atoi("2147483647"));
    printf("%d\n", ft_atoi(""));
    printf("%d\n", ft_atoi("  -"));
    return 0;
}
''', b"42\n0\n-12\n-2147483648\n2147483647\n0\n0\n")

    base_c = r'''static int base_len(char *base)
{
    int i;
    int j;
    i = 0;
    while (base[i])
    {
        if (base[i] == '+' || base[i] == '-' || base[i] == ' '
            || (base[i] >= 9 && base[i] <= 13))
            return (0);
        j = i + 1;
        while (base[j])
        {
            if (base[j] == base[i])
                return (0);
            j++;
        }
        i++;
    }
    if (i < 2)
        return (0);
    return (i);
}
'''
    ex = Ex("C04", "ex04", "ft_putnbr_base", "Objects", ["write"], ["ft_putnbr_base.c"])
    ex.add_sources({"ft_putnbr_base.c": "#include <unistd.h>\n" + base_c + r'''
static void rec(unsigned int n, char *base, unsigned int bl)
{
    if (n >= bl)
        rec(n / bl, base, bl);
    write(1, &base[n % bl], 1);
}
void ft_putnbr_base(int nbr, char *base)
{
    int bl;
    bl = base_len(base);
    if (!bl)
        return ;
    if (nbr < 0)
    {
        write(1, "-", 1);
        rec(-(unsigned int)nbr, base, (unsigned int)bl);
    }
    else
        rec((unsigned int)nbr, base, (unsigned int)bl);
}
'''})
    add_func(ex, "base", r'''#include <unistd.h>
void ft_putnbr_base(int nbr, char *base);
static void nl(void){write(1, "\n", 1);}
int main(void){
    ft_putnbr_base(42, "01"); nl();
    ft_putnbr_base(-42, "01"); nl();
    ft_putnbr_base(255, "0123456789ABCDEF"); nl();
    ft_putnbr_base(0, "01"); nl();
    ft_putnbr_base(-2147483648, "0123456789"); nl();
    ft_putnbr_base(5, "0"); nl();
    ft_putnbr_base(5, "aba"); nl();
    ft_putnbr_base(5, "+1"); nl();
    ft_putnbr_base(5, "01 "); write(1, "END\n", 4);
    return 0;
}
''', b"101010\n-101010\nFF\n0\n-2147483648\n\n\n\nEND\n")

    ex = Ex("C04", "ex05", "ft_atoi_base", "Objects", [], ["ft_atoi_base.c"])
    ex.add_sources({"ft_atoi_base.c": base_c + r'''
int ft_atoi_base(char *str, char *base)
{
    int i;
    int sign;
    int bl;
    int v;
    int j;
    long n;
    bl = base_len(base);
    if (!bl)
        return (0);
    i = 0;
    sign = 1;
    n = 0;
    while (str[i] == ' ' || (str[i] >= 9 && str[i] <= 13))
        i++;
    while (str[i] == '+' || str[i] == '-')
    {
        if (str[i] == '-')
            sign = -sign;
        i++;
    }
    while (str[i])
    {
        v = -1;
        j = 0;
        while (j < bl)
        {
            if (base[j] == str[i])
                v = j;
            j++;
        }
        if (v < 0)
            break ;
        n = n * bl + v;
        i++;
    }
    return ((int)(sign * n));
}
'''})
    add_func(ex, "ab", r'''#include <stdio.h>
int ft_atoi_base(char *s, char *b);
int main(void){
    printf("%d\n", ft_atoi_base("101010", "01"));
    printf("%d\n", ft_atoi_base("  --+-101010", "01"));
    printf("%d\n", ft_atoi_base("ff", "0123456789abcdef"));
    printf("%d\n", ft_atoi_base("42", "0"));
    printf("%d\n", ft_atoi_base("bca", "abc"));
    printf("%d\n", ft_atoi_base("-2147483648", "0123456789"));
    return 0;
}
''', b"42\n-42\n255\n0\n15\n-2147483648\n")


def build_c05(Ex, add_func):
    ex = Ex("C05", "ex00", "ft_iterative_factorial", "Objects", [], ["ft_iterative_factorial.c"])
    ex.add_sources({"ft_iterative_factorial.c": r'''int ft_iterative_factorial(int nb)
{
    int r;
    int i;
    if (nb < 0)
        return (0);
    r = 1;
    i = 1;
    while (i <= nb)
    {
        r = r * i;
        i++;
    }
    return (r);
}
'''})
    fact_main = r'''#include <stdio.h>
int FUNC(int nb);
int main(void){
    printf("%d\n", FUNC(-1));
    printf("%d\n", FUNC(0));
    printf("%d\n", FUNC(1));
    printf("%d\n", FUNC(5));
    printf("%d\n", FUNC(12));
    return 0;
}
'''
    add_func(ex, "f", fact_main.replace("FUNC", "ft_iterative_factorial"), b"0\n1\n1\n120\n479001600\n")

    ex = Ex("C05", "ex01", "ft_recursive_factorial", "Objects", [], ["ft_recursive_factorial.c"])
    ex.add_sources({"ft_recursive_factorial.c": r'''int ft_recursive_factorial(int nb)
{
    if (nb < 0)
        return (0);
    if (nb == 0)
        return (1);
    return (nb * ft_recursive_factorial(nb - 1));
}
'''})
    add_func(ex, "f", fact_main.replace("FUNC", "ft_recursive_factorial"), b"0\n1\n1\n120\n479001600\n")

    pow_c = r'''int FUNC(int nb, int power)
{
    if (power < 0)
        return (0);
    if (power == 0)
        return (1);
    BODY
}
'''
    pow_main = r'''#include <stdio.h>
int FUNC(int nb, int power);
int main(void){
    printf("%d\n", FUNC(2, 3));
    printf("%d\n", FUNC(2, 0));
    printf("%d\n", FUNC(0, 0));
    printf("%d\n", FUNC(2, -1));
    printf("%d\n", FUNC(-2, 3));
    printf("%d\n", FUNC(5, 1));
    return 0;
}
'''
    expect_pow = b"8\n1\n1\n0\n-8\n5\n"
    ex = Ex("C05", "ex02", "ft_iterative_power", "Objects", [], ["ft_iterative_power.c"])
    ex.add_sources({"ft_iterative_power.c": pow_c.replace("FUNC", "ft_iterative_power").replace(
        "BODY", "{\n\tint r;\n\tint i;\n\tr = 1;\n\ti = 0;\n\twhile (i < power)\n\t{\n\t\tr = r * nb;\n\t\ti++;\n\t}\n\treturn (r);\n}"
    )})
    add_func(ex, "p", pow_main.replace("FUNC", "ft_iterative_power"), expect_pow)

    ex = Ex("C05", "ex03", "ft_recursive_power", "Objects", [], ["ft_recursive_power.c"])
    ex.add_sources({"ft_recursive_power.c": r'''int ft_recursive_power(int nb, int power)
{
    if (power < 0)
        return (0);
    if (power == 0)
        return (1);
    return (nb * ft_recursive_power(nb, power - 1));
}
'''})
    add_func(ex, "p", pow_main.replace("FUNC", "ft_recursive_power"), expect_pow)

    ex = Ex("C05", "ex04", "ft_fibonacci", "Objects", [], ["ft_fibonacci.c"])
    ex.add_sources({"ft_fibonacci.c": r'''int ft_fibonacci(int index)
{
    if (index < 0)
        return (-1);
    if (index < 2)
        return (index);
    return (ft_fibonacci(index - 1) + ft_fibonacci(index - 2));
}
'''})
    add_func(ex, "fib", r'''#include <stdio.h>
int ft_fibonacci(int index);
int main(void){
    printf("%d\n", ft_fibonacci(-1));
    printf("%d\n", ft_fibonacci(0));
    printf("%d\n", ft_fibonacci(1));
    printf("%d\n", ft_fibonacci(7));
    printf("%d\n", ft_fibonacci(10));
    return 0;
}
''', b"-1\n0\n1\n13\n55\n")

    ex = Ex("C05", "ex05", "ft_sqrt", "Objects", [], ["ft_sqrt.c"])
    ex.add_sources({"ft_sqrt.c": r'''int ft_sqrt(int nb)
{
    int i;
    if (nb <= 0)
        return (0);
    i = 0;
    while (i <= 46340 && i * i <= nb)
    {
        if (i * i == nb)
            return (i);
        i++;
    }
    return (0);
}
'''})
    add_func(ex, "sq", r'''#include <stdio.h>
int ft_sqrt(int nb);
int main(void){
    printf("%d\n", ft_sqrt(0));
    printf("%d\n", ft_sqrt(1));
    printf("%d\n", ft_sqrt(2));
    printf("%d\n", ft_sqrt(4));
    printf("%d\n", ft_sqrt(-4));
    printf("%d\n", ft_sqrt(2147395600));
    return 0;
}
''', b"0\n1\n0\n2\n0\n46340\n")

    prime = r'''int ft_is_prime(int nb)
{
    int i;
    if (nb < 2)
        return (0);
    i = 2;
    while (i <= nb / i)
    {
        if (nb % i == 0)
            return (0);
        i++;
    }
    return (1);
}
'''
    ex = Ex("C05", "ex06", "ft_is_prime", "Objects", [], ["ft_is_prime.c"])
    ex.add_sources({"ft_is_prime.c": prime})
    add_func(ex, "p", r'''#include <stdio.h>
int ft_is_prime(int nb);
int main(void){
    printf("%d\n", ft_is_prime(-1));
    printf("%d\n", ft_is_prime(0));
    printf("%d\n", ft_is_prime(1));
    printf("%d\n", ft_is_prime(2));
    printf("%d\n", ft_is_prime(4));
    printf("%d\n", ft_is_prime(17));
    return 0;
}
''', b"0\n0\n0\n1\n0\n1\n")

    ex = Ex("C05", "ex07", "ft_find_next_prime", "Objects", [], ["ft_find_next_prime.c"])
    ex.add_sources({"ft_find_next_prime.c": prime + r'''
int ft_find_next_prime(int nb)
{
    if (nb < 2)
        nb = 2;
    while (!ft_is_prime(nb))
        nb++;
    return (nb);
}
'''})
    add_func(ex, "n", r'''#include <stdio.h>
int ft_find_next_prime(int nb);
int main(void){
    printf("%d\n", ft_find_next_prime(-4));
    printf("%d\n", ft_find_next_prime(0));
    printf("%d\n", ft_find_next_prime(2));
    printf("%d\n", ft_find_next_prime(8));
    printf("%d\n", ft_find_next_prime(14));
    return 0;
}
''', b"2\n2\n2\n11\n17\n")

    ex = Ex("C05", "ex08", "ft_ten_queens_puzzle", "Objects", ["write"], ["ft_ten_queens_puzzle.c"], timeout=8000)
    ex.add_sources({"ft_ten_queens_puzzle.c": r'''#include <unistd.h>
static int g_col[10];
static int g_count;
static void print_one(void)
{
    char s[11];
    int i;
    i = 0;
    while (i < 10)
    {
        s[i] = (char)('0' + g_col[i]);
        i++;
    }
    s[10] = '\n';
    write(1, s, 11);
}
static int ok(int row, int c)
{
    int r;
    int d;
    r = 0;
    while (r < row)
    {
        d = g_col[r] - c;
        if (d < 0)
            d = -d;
        if (g_col[r] == c || d == row - r)
            return (0);
        r++;
    }
    return (1);
}
static void rec(int row)
{
    int c;
    if (row == 10)
    {
        print_one();
        g_count++;
        return ;
    }
    c = 0;
    while (c < 10)
    {
        if (ok(row, c))
        {
            g_col[row] = c;
            rec(row + 1);
        }
        c++;
    }
}
int ft_ten_queens_puzzle(void)
{
    g_count = 0;
    rec(0);
    return (g_count);
}
'''})
    lines = []
    col = [-1] * 10

    def ok(row, c):
        for r in range(row):
            if col[r] == c or abs(col[r] - c) == row - r:
                return False
        return True

    def rec(row):
        if row == 10:
            lines.append("".join(str(c) for c in col))
            return
        for c in range(10):
            if ok(row, c):
                col[row] = c
                rec(row + 1)

    rec(0)
    if len(lines) != 724:
        raise SystemExit(f"queens oracle {len(lines)}")
    expect = ("".join(s + "\n" for s in lines) + "COUNT 724\n").encode()
    add_func(ex, "q", r'''#include <stdio.h>
int ft_ten_queens_puzzle(void);
int main(void){
    int n = ft_ten_queens_puzzle();
    printf("COUNT %d\n", n);
    return 0;
}
''', expect)


def build_c06(Ex, add_prog):
    ex = Ex("C06", "ex00", "ft_print_program_name", "Program", ["write"], ["ft_print_program_name.c"])
    ex.add_sources({"ft_print_program_name.c": r'''#include <unistd.h>
int main(int argc, char **argv)
{
    int i;
    (void)argc;
    i = 0;
    while (argv[0][i])
        i++;
    write(1, argv[0], i);
    write(1, "\n", 1);
    return (0);
}
'''})
    add_prog(ex, "name", [], b"", [], "argv0")

    ex = Ex("C06", "ex01", "ft_print_params", "Program", ["write"], ["ft_print_params.c"])
    ex.add_sources({"ft_print_params.c": r'''#include <unistd.h>
static void line(char *s)
{
    int i;
    i = 0;
    while (s[i])
        i++;
    write(1, s, i);
    write(1, "\n", 1);
}
int main(int argc, char **argv)
{
    int i;
    i = 1;
    while (i < argc)
    {
        line(argv[i]);
        i++;
    }
    return (0);
}
'''})
    add_prog(ex, "none", [], b"", [], "lines")
    add_prog(ex, "two", ["b", "a"], b"", [], "lines")

    ex = Ex("C06", "ex02", "ft_rev_params", "Program", ["write"], ["ft_rev_params.c"])
    ex.add_sources({"ft_rev_params.c": r'''#include <unistd.h>
static void line(char *s)
{
    int i;
    i = 0;
    while (s[i])
        i++;
    write(1, s, i);
    write(1, "\n", 1);
}
int main(int argc, char **argv)
{
    int i;
    i = argc - 1;
    while (i > 0)
    {
        line(argv[i]);
        i--;
    }
    return (0);
}
'''})
    add_prog(ex, "rev", ["a", "b", "c"], b"", [], "rev")

    ex = Ex("C06", "ex03", "ft_sort_params", "Program", ["write"], ["ft_sort_params.c"])
    ex.add_sources({"ft_sort_params.c": r'''#include <unistd.h>
static int cmp(char *a, char *b)
{
    int i;
    i = 0;
    while (a[i] && a[i] == b[i])
        i++;
    return ((unsigned char)a[i] - (unsigned char)b[i]);
}
static void line(char *s)
{
    int i;
    i = 0;
    while (s[i])
        i++;
    write(1, s, i);
    write(1, "\n", 1);
}
int main(int argc, char **argv)
{
    int i;
    int j;
    char *tmp;
    i = 1;
    while (i < argc)
    {
        j = 1;
        while (j + 1 < argc)
        {
            if (cmp(argv[j], argv[j + 1]) > 0)
            {
                tmp = argv[j];
                argv[j] = argv[j + 1];
                argv[j + 1] = tmp;
            }
            j++;
        }
        i++;
    }
    i = 1;
    while (i < argc)
    {
        line(argv[i]);
        i++;
    }
    return (0);
}
'''})
    add_prog(ex, "sort", ["b", "a", "a", "c"], b"", [], "sorted")


def build_c07(Ex, add_func):
    ex = Ex("C07", "ex00", "ft_strdup", "Objects", ["malloc"], ["ft_strdup.c"])
    ex.add_sources({"ft_strdup.c": r'''#include <stdlib.h>
char *ft_strdup(char *src)
{
    int n;
    int i;
    char *d;
    n = 0;
    while (src[n])
        n++;
    d = malloc((unsigned)n + 1);
    if (!d)
        return (0);
    i = 0;
    while (i <= n)
    {
        d[i] = src[i];
        i++;
    }
    return (d);
}
'''})
    add_func(ex, "dup", r'''#include <stdio.h>
#include <stdlib.h>
char *ft_strdup(char *src);
int main(void){
    char *a = ft_strdup("hello");
    char *b = ft_strdup("");
    printf("%s\n[%s]\n", a, b);
    free(a);
    free(b);
    return 0;
}
''', b"hello\n[]\n")

    ex = Ex("C07", "ex01", "ft_range", "Objects", ["malloc"], ["ft_range.c"])
    ex.add_sources({"ft_range.c": r'''#include <stdlib.h>
int *ft_range(int min, int max)
{
    int n;
    int i;
    int *p;
    if (min >= max)
        return (0);
    n = max - min;
    p = malloc(sizeof(int) * (unsigned)n);
    if (!p)
        return (0);
    i = 0;
    while (i < n)
    {
        p[i] = min + i;
        i++;
    }
    return (p);
}
'''})
    add_func(ex, "rg", r'''#include <stdio.h>
#include <stdlib.h>
int *ft_range(int min, int max);
int main(void){
    int *p = ft_range(0, 3);
    int *n = ft_range(-2, 1);
    printf("%d %d %d\n", p[0], p[1], p[2]);
    printf("%d %d %d\n", n[0], n[1], n[2]);
    printf("%d\n", ft_range(5, 5) == 0);
    printf("%d\n", ft_range(3, 1) == 0);
    free(p);
    free(n);
    return 0;
}
''', b"0 1 2\n-2 -1 0\n1\n1\n")

    ex = Ex("C07", "ex02", "ft_ultimate_range", "Objects", ["malloc"], ["ft_ultimate_range.c"])
    ex.add_sources({"ft_ultimate_range.c": r'''#include <stdlib.h>
int ft_ultimate_range(int **range, int min, int max)
{
    int n;
    int i;
    if (min >= max)
    {
        *range = 0;
        return (0);
    }
    n = max - min;
    *range = malloc(sizeof(int) * (unsigned)n);
    if (!*range)
        return (-1);
    i = 0;
    while (i < n)
    {
        (*range)[i] = min + i;
        i++;
    }
    return (n);
}
'''})
    add_func(ex, "ur", r'''#include <stdio.h>
#include <stdlib.h>
int ft_ultimate_range(int **range, int min, int max);
int main(void){
    int *p = 0;
    int n = ft_ultimate_range(&p, 0, 3);
    printf("%d %d %d %d\n", n, p[0], p[1], p[2]);
    free(p);
    p = (int *)1;
    n = ft_ultimate_range(&p, 2, 2);
    printf("%d %d\n", n, p == 0);
    return 0;
}
''', b"3 0 1 2\n0 1\n")

    ex = Ex("C07", "ex03", "ft_strjoin", "Objects", ["malloc"], ["ft_strjoin.c"])
    ex.add_sources({"ft_strjoin.c": r'''#include <stdlib.h>
static int slen(char *s)
{
    int i;
    i = 0;
    while (s[i])
        i++;
    return (i);
}
char *ft_strjoin(int size, char **strs, char *sep)
{
    int i;
    int j;
    int k;
    int total;
    char *d;
    if (size <= 0)
    {
        d = malloc(1);
        if (d)
            d[0] = 0;
        return (d);
    }
    total = 0;
    i = 0;
    while (i < size)
        total += slen(strs[i++]);
    total += slen(sep) * (size - 1);
    d = malloc((unsigned)total + 1);
    if (!d)
        return (0);
    k = 0;
    i = 0;
    while (i < size)
    {
        j = 0;
        while (strs[i][j])
            d[k++] = strs[i][j++];
        if (i + 1 < size)
        {
            j = 0;
            while (sep[j])
                d[k++] = sep[j++];
        }
        i++;
    }
    d[k] = 0;
    return (d);
}
'''})
    add_func(ex, "join", r'''#include <stdio.h>
#include <stdlib.h>
char *ft_strjoin(int size, char **strs, char *sep);
int main(void){
    char *a[] = {"ab", "cd", "ef"};
    char *b[] = {"", ""};
    char *s = ft_strjoin(3, a, ",");
    char *z = ft_strjoin(0, a, ",");
    char *o = ft_strjoin(1, a, "x");
    char *e = ft_strjoin(2, b, "-");
    printf("%s\n[%s]\n%s\n[%s]\n", s, z, o, e);
    free(s); free(z); free(o); free(e);
    return 0;
}
''', b"ab,cd,ef\n[]\nab\n[-]\n")

    ex = Ex("C07", "ex04", "ft_convert_base", "Objects", ["malloc", "free"], ["ft_convert_base.c", "ft_convert_base2.c"])
    # The subject asks for two files: the base helpers live in ft_convert_base2.c.
    ex.add_sources({"ft_convert_base2.c": r'''int base_len(char *base)
{
    int i;
    int j;
    i = 0;
    while (base[i])
    {
        if (base[i] == '+' || base[i] == '-' || base[i] == ' '
            || (base[i] >= 9 && base[i] <= 13))
            return (0);
        j = i + 1;
        while (base[j])
        {
            if (base[j] == base[i])
                return (0);
            j++;
        }
        i++;
    }
    if (i < 2)
        return (0);
    return (i);
}
int digit(char c, char *base, int bl)
{
    int i;
    i = 0;
    while (i < bl)
    {
        if (base[i] == c)
            return (i);
        i++;
    }
    return (-1);
}
''', "ft_convert_base.c": r'''#include <stdlib.h>
int base_len(char *base);
int digit(char c, char *base, int bl);
static long parse(char *str, char *base, int bl)
{
    int i;
    int sign;
    int v;
    long n;
    i = 0;
    sign = 1;
    n = 0;
    while (str[i] == ' ' || (str[i] >= 9 && str[i] <= 13))
        i++;
    while (str[i] == '+' || str[i] == '-')
    {
        if (str[i] == '-')
            sign = -sign;
        i++;
    }
    while ((v = digit(str[i], base, bl)) >= 0)
    {
        n = n * bl + v;
        i++;
    }
    return (sign * n);
}
char *ft_convert_base(char *nbr, char *base_from, char *base_to)
{
    int from;
    int to;
    long n;
    unsigned long v;
    int neg;
    char tmp[80];
    int k;
    char *out;
    int i;
    from = base_len(base_from);
    to = base_len(base_to);
    if (!from || !to || !nbr)
        return (0);
    n = parse(nbr, base_from, from);
    neg = n < 0;
    v = neg ? (unsigned long)(-n) : (unsigned long)n;
    k = 0;
    if (v == 0)
        tmp[k++] = base_to[0];
    while (v)
    {
        tmp[k++] = base_to[v % (unsigned)to];
        v /= (unsigned)to;
    }
    out = malloc((unsigned)k + (unsigned)neg + 1);
    if (!out)
        return (0);
    i = 0;
    if (neg)
        out[i++] = '-';
    while (k > 0)
        out[i++] = tmp[--k];
    out[i] = 0;
    return (out);
}
'''})
    add_func(ex, "cv", r'''#include <stdio.h>
#include <stdlib.h>
char *ft_convert_base(char *nbr, char *from, char *to);
static void show(char *s){ if (!s) printf("NULL\n"); else { printf("%s\n", s); free(s); } }
int main(void){
    show(ft_convert_base("  --101010", "01", "0123456789"));
    show(ft_convert_base("-ff", "0123456789abcdef", "0123456789"));
    show(ft_convert_base("0", "0123456789", "01"));
    show(ft_convert_base("42", "0123456789", "0"));
    show(ft_convert_base("-2147483648", "0123456789", "0123456789"));
    return 0;
}
''', b"42\n-255\n0\nNULL\n-2147483648\n")

    split = r'''#include <stdlib.h>
static int is_sep(char c, char *charset)
{
    int i;
    i = 0;
    while (charset[i])
    {
        if (charset[i] == c)
            return (1);
        i++;
    }
    return (0);
}
char **ft_split(char *str, char *charset)
{
    int i;
    int n;
    int w;
    char **out;
    n = 0;
    i = 0;
    while (str[i])
    {
        while (str[i] && is_sep(str[i], charset))
            i++;
        if (str[i])
        {
            n++;
            while (str[i] && !is_sep(str[i], charset))
                i++;
        }
    }
    out = malloc(sizeof(char *) * (unsigned)(n + 1));
    if (!out)
        return (0);
    i = 0;
    w = 0;
    while (str[i])
    {
        int start;
        int len;
        int k;
        while (str[i] && is_sep(str[i], charset))
            i++;
        if (!str[i])
            break ;
        start = i;
        while (str[i] && !is_sep(str[i], charset))
            i++;
        len = i - start;
        out[w] = malloc((unsigned)len + 1);
        if (!out[w])
            return (0);
        k = 0;
        while (k < len)
        {
            out[w][k] = str[start + k];
            k++;
        }
        out[w][len] = 0;
        w++;
    }
    out[w] = 0;
    return (out);
}
'''
    split_main = r'''#include <stdio.h>
#include <stdlib.h>
char **ft_split(char *str, char *charset);
static void show(char *s, char *cs){
    char **p = ft_split(s, cs);
    int i = 0;
    while (p[i]) {
        if (i) printf("|");
        printf("%s", p[i]);
        free(p[i]);
        i++;
    }
    printf("#%d\n", i);
    free(p);
}
int main(void){
    show("a,b,,c", ",");
    show("", ",");
    show("abc", "");
    show(",,a,", ",");
    show("  x  y ", " ");
    return 0;
}
'''

    def split_py(s, charset):
        if charset == "":
            return [s] if s else []
        seps = set(charset)
        out = []
        cur = []
        for ch in s:
            if ch in seps:
                if cur:
                    out.append("".join(cur))
                    cur = []
            else:
                cur.append(ch)
        if cur:
            out.append("".join(cur))
        return out

    def fmt(s, cs):
        parts = split_py(s, cs)
        return ("|".join(parts) + f"#{len(parts)}\n").encode()

    expect_split = b"".join([
        fmt("a,b,,c", ","),
        fmt("", ","),
        fmt("abc", ""),
        fmt(",,a,", ","),
        fmt("  x  y ", " "),
    ])
    ex = Ex("C07", "ex05", "ft_split", "Objects", ["malloc"], ["ft_split.c"])
    ex.add_sources({"ft_split.c": split})
    add_func(ex, "sp", split_main, expect_split)
    return split, split_main, expect_split


def build_c08(Ex, add_func):
    ex = Ex("C08", "ex00", "ft.h", "Header", [], ["ft.h"])
    ex.add_sources({"ft.h": r'''#ifndef FT_H
# define FT_H
void ft_putchar(char c);
void ft_swap(int *a, int *b);
void ft_putstr(char *str);
int ft_strlen(char *str);
int ft_strcmp(char *s1, char *s2);
#endif
'''})
    add_func(ex, "h", r'''#include "ft.h"
#include "ft.h"
#include <stdio.h>
void ft_putchar(char c){(void)c;}
void ft_swap(int *a, int *b){int t=*a;*a=*b;*b=t;}
void ft_putstr(char *s){(void)s;}
int ft_strlen(char *s){int i=0;while(s[i])i++;return i;}
int ft_strcmp(char *a, char *b){(void)a;(void)b;return 0;}
int main(void){
    int x=1, y=2;
    ft_swap(&x, &y);
    if (ft_strlen("hi") == 2 && x == 2 && y == 1)
        printf("OK\n");
    else
        printf("KO\n");
    return 0;
}
''', b"OK\n")

    ex = Ex("C08", "ex01", "ft_boolean.h", "Header", [], ["ft_boolean.h"])
    ex.add_sources({"ft_boolean.h": r'''#ifndef FT_BOOLEAN_H
# define FT_BOOLEAN_H
# include <unistd.h>
# define TRUE 1
# define FALSE 0
# define SUCCESS 0
# define EVEN(nbr) ((nbr) % 2 == 0)
# define EVEN_MSG "I have an even number of arguments.\n"
# define ODD_MSG "I have an odd number of arguments.\n"
typedef int t_bool;
#endif
'''})
    bool_main = r'''#include "ft_boolean.h"
#include "ft_boolean.h"
#include <stdio.h>
int main(int argc, char **argv){
    (void)argv;
    if (EVEN(argc - 1))
        printf("%s", EVEN_MSG);
    else
        printf("%s", ODD_MSG);
    printf("%d %d %d\n", TRUE, FALSE, SUCCESS);
    return SUCCESS;
}
'''
    add_func(ex, "even", bool_main, b"I have an even number of arguments.\n1 0 0\n")
    add_func(ex, "odd", bool_main, b"I have an odd number of arguments.\n1 0 0\n", args=["x"])

    ex = Ex("C08", "ex02", "ft_abs.h", "Header", [], ["ft_abs.h"])
    ex.add_sources({"ft_abs.h": r'''#ifndef FT_ABS_H
# define FT_ABS_H
# define ABS(Value) ((Value) < 0 ? -(Value) : (Value))
#endif
'''})
    add_func(ex, "abs", r'''#include "ft_abs.h"
#include "ft_abs.h"
#include <stdio.h>
int main(void){
    int n = -5;
    printf("%d %d %d\n", ABS(n), ABS(5), ABS(0));
    return 0;
}
''', b"5 5 0\n")

    ex = Ex("C08", "ex03", "ft_point.h", "Header", [], ["ft_point.h"])
    ex.add_sources({"ft_point.h": r'''#ifndef FT_POINT_H
# define FT_POINT_H
typedef struct s_point
{
    int x;
    int y;
} t_point;
#endif
'''})
    add_func(ex, "pt", r'''#include "ft_point.h"
#include "ft_point.h"
#include <stdio.h>
void set_point(t_point *p){ p->x = 42; p->y = 21; }
int main(void){
    t_point p;
    set_point(&p);
    printf("%d %d\n", p.x, p.y);
    return 0;
}
''', b"42 21\n")

    ex = Ex("C08", "ex04", "ft_strs_to_tab", "Objects", ["malloc", "free"], ["ft_strs_to_tab.c"])
    ex.add_sources({"ft_strs_to_tab.c": r'''#include "ft_stock_str.h"
#include <stdlib.h>
static int slen(char *s)
{
    int i;
    i = 0;
    while (s[i])
        i++;
    return (i);
}
static char *sdup(char *s)
{
    int n;
    int i;
    char *d;
    n = slen(s);
    d = malloc((unsigned)n + 1);
    if (!d)
        return (0);
    i = 0;
    while (i <= n)
    {
        d[i] = s[i];
        i++;
    }
    return (d);
}
struct s_stock_str *ft_strs_to_tab(int ac, char **av)
{
    t_stock_str *tab;
    int i;
    tab = malloc(sizeof(*tab) * (unsigned)(ac + 1));
    if (!tab)
        return (0);
    i = 0;
    while (i < ac)
    {
        tab[i].size = slen(av[i]);
        tab[i].str = av[i];
        tab[i].copy = sdup(av[i]);
        i++;
    }
    tab[i].size = 0;
    tab[i].str = 0;
    tab[i].copy = 0;
    return (tab);
}
'''})
    add_func(ex, "tab", r'''#include "ft_stock_str.h"
#include <stdio.h>
#include <stdlib.h>
struct s_stock_str *ft_strs_to_tab(int ac, char **av);
int main(void){
    char *av[] = {"hello", "", "42"};
    t_stock_str *t = ft_strs_to_tab(3, av);
    int i = 0;
    while (t[i].str) {
        printf("%d [%s] [%s] %d\n", t[i].size, t[i].str, t[i].copy, t[i].str == av[i]);
        i++;
    }
    t[0].copy[0] = 'X';
    printf("after %s\n", av[0]);
    i = 0;
    while (t[i].str) { free(t[i].copy); i++; }
    free(t);
    return 0;
}
''', b"5 [hello] [hello] 1\n0 [] [] 1\n2 [42] [42] 1\nafter hello\n", headers={"ft_stock_str.h": STOCK})

    ex = Ex("C08", "ex05", "ft_show_tab", "Objects", ["write"], ["ft_show_tab.c"])
    ex.add_sources({"ft_show_tab.c": r'''#include "ft_stock_str.h"
#include <unistd.h>
static void put(char *s)
{
    int i;
    i = 0;
    if (!s)
        return ;
    while (s[i])
        i++;
    write(1, s, i);
}
static void num(int n)
{
    char buf[16];
    int i;
    unsigned int v;
    if (n < 0)
    {
        write(1, "-", 1);
        v = (unsigned int)(-n);
    }
    else
        v = (unsigned int)n;
    if (v == 0)
    {
        write(1, "0", 1);
        return ;
    }
    i = 0;
    while (v)
    {
        buf[i++] = (char)('0' + (v % 10));
        v /= 10;
    }
    while (i > 0)
        write(1, &buf[--i], 1);
}
void ft_show_tab(struct s_stock_str *par)
{
    int i;
    i = 0;
    while (par[i].str)
    {
        put(par[i].str);
        write(1, "\n", 1);
        num(par[i].size);
        write(1, "\n", 1);
        put(par[i].copy);
        write(1, "\n", 1);
        i++;
    }
}
'''})
    add_func(ex, "show", r'''#include "ft_stock_str.h"
void ft_show_tab(struct s_stock_str *par);
int main(void){
    char hi[] = "hi";
    char HI[] = "HI";
    char empty[] = "";
    t_stock_str tab[3];
    tab[0].size = 2; tab[0].str = hi; tab[0].copy = HI;
    tab[1].size = 0; tab[1].str = empty; tab[1].copy = empty;
    tab[2].size = 0; tab[2].str = 0; tab[2].copy = 0;
    ft_show_tab(tab);
    return 0;
}
''', b"hi\n2\nHI\n\n0\n\n", headers={"ft_stock_str.h": STOCK})
