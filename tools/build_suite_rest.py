"""Second half of the suite generator. Imported by build_suite.py."""
from __future__ import annotations

import itertools
from pathlib import Path

STOCK = '''#ifndef FT_STOCK_STR_H
# define FT_STOCK_STR_H
typedef struct s_stock_str
{
    int size;
    char *str;
    char *copy;
} t_stock_str;
#endif
'''

CREATE = '''#include "ft_list.h"
#include <stdlib.h>
t_list *ft_create_elem(void *data)
{
    t_list *n;
    n = malloc(sizeof(*n));
    if (!n)
        return (0);
    n->data = data;
    n->next = 0;
    return (n);
}
'''

BTREE = '''#include "ft_btree.h"
#include <stdlib.h>
t_btree *btree_create_node(void *item)
{
    t_btree *n;
    n = malloc(sizeof(*n));
    if (!n)
        return (0);
    n->item = item;
    n->left = 0;
    n->right = 0;
    return (n);
}
'''

LIST_H = '''#ifndef FT_LIST_H
# define FT_LIST_H
typedef struct s_list
{
    struct s_list *next;
    void *data;
} t_list;
{proto}
#endif
'''

BTREE_H = '''#ifndef FT_BTREE_H
# define FT_BTREE_H
typedef struct s_btree
{
    struct s_btree *left;
    struct s_btree *right;
    void *item;
} t_btree;
{proto}
#endif
'''


def c_escape(s: str) -> str:
    return s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n").replace("\t", "\\t")


def build_rest(Ex, add_func, add_prog, add_lib, H):
    build_c01(Ex, add_func, H)
    build_c02(Ex, add_func)
    from build_suite_more import build_from_c03
    build_from_c03(Ex, add_func, add_prog, add_lib, H)


def build_c01(Ex, add_func, H):
    ex = Ex("C01", "ex00", "ft_ft", "Objects", [], ["ft_ft.c"])
    ex.add_sources({"ft_ft.c": "void ft_ft(int *nbr)\n{\n    *nbr = 42;\n}\n"})
    add_func(ex, "set", '''#include <stdio.h>
void ft_ft(int *nbr);
int main(void){int n=0;ft_ft(&n);printf("%d\\n", n);return 0;}
''', b"42\n")

    ex = Ex("C01", "ex01", "ft_ultimate_ft", "Objects", [], ["ft_ultimate_ft.c"])
    ex.add_sources({"ft_ultimate_ft.c": "void ft_ultimate_ft(int *********nbr)\n{\n    *********nbr = 42;\n}\n"})
    add_func(ex, "nine", '''#include <stdio.h>
void ft_ultimate_ft(int *********nbr);
int main(void){
    int n=0; int *p1=&n; int **p2=&p1; int ***p3=&p2; int ****p4=&p3;
    int *****p5=&p4; int ******p6=&p5; int *******p7=&p6; int ********p8=&p7; int *********p9=&p8;
    ft_ultimate_ft(p9);
    printf("%d\\n", n);
    return 0;
}
''', b"42\n")

    ex = Ex("C01", "ex02", "ft_swap", "Objects", [], ["ft_swap.c"])
    ex.add_sources({"ft_swap.c": H["swap"]})
    add_func(ex, "swap", '''#include <stdio.h>
void ft_swap(int *a, int *b);
int main(void){int a=1,b=2;ft_swap(&a,&b);printf("%d %d\\n", a, b);ft_swap(&a,&a);printf("%d\\n", a);return 0;}
''', b"2 1\n2\n")

    ex = Ex("C01", "ex03", "ft_div_mod", "Objects", [], ["ft_div_mod.c"])
    ex.add_sources({"ft_div_mod.c": "void ft_div_mod(int a, int b, int *div, int *mod)\n{\n    *div = a / b;\n    *mod = a % b;\n}\n"})
    add_func(ex, "dm", '''#include <stdio.h>
void ft_div_mod(int a, int b, int *d, int *m);
int main(void){int d,m;ft_div_mod(14,3,&d,&m);printf("%d %d\\n", d, m);ft_div_mod(-7,3,&d,&m);printf("%d %d\\n", d, m);return 0;}
''', b"4 2\n-2 -1\n")

    ex = Ex("C01", "ex04", "ft_ultimate_div_mod", "Objects", [], ["ft_ultimate_div_mod.c"])
    ex.add_sources({"ft_ultimate_div_mod.c": "void ft_ultimate_div_mod(int *a, int *b)\n{\n    int d;\n    int m;\n    d = *a / *b;\n    m = *a % *b;\n    *a = d;\n    *b = m;\n}\n"})
    add_func(ex, "udm", '''#include <stdio.h>
void ft_ultimate_div_mod(int *a, int *b);
int main(void){int a=14,b=3;ft_ultimate_div_mod(&a,&b);printf("%d %d\\n", a, b);return 0;}
''', b"4 2\n")

    ex = Ex("C01", "ex05", "ft_putstr", "Objects", ["write"], ["ft_putstr.c"])
    ex.add_sources({"ft_putstr.c": H["putstr"]})
    add_func(ex, "ps", '''void ft_putstr(char *s);
int main(void){ft_putstr("");ft_putstr("Hello");ft_putstr("\\n");return 0;}
''', b"Hello\n")

    ex = Ex("C01", "ex06", "ft_strlen", "Objects", [], ["ft_strlen.c"])
    ex.add_sources({"ft_strlen.c": H["strlen"]})
    add_func(ex, "len", '''#include <stdio.h>
int ft_strlen(char *s);
int main(void){printf("%d\\n%d\\n%d\\n", ft_strlen(""), ft_strlen("a"), ft_strlen("hello"));return 0;}
''', b"0\n1\n5\n")

    ex = Ex("C01", "ex07", "ft_rev_int_tab", "Objects", [], ["ft_rev_int_tab.c"])
    ex.add_sources({"ft_rev_int_tab.c": '''void ft_rev_int_tab(int *tab, int size)
{
    int i;
    int t;
    i = 0;
    while (i < size / 2)
    {
        t = tab[i];
        tab[i] = tab[size - 1 - i];
        tab[size - 1 - i] = t;
        i++;
    }
}
'''})
    add_func(ex, "rev", '''#include <stdio.h>
void ft_rev_int_tab(int *tab, int size);
int main(void){
    int a[]={1,2,3,4,5}; int i=0; ft_rev_int_tab(a,5);
    while(i<5){printf("%d", a[i]); i++;}
    printf("\\n");
    ft_rev_int_tab(a,0); printf("ok\\n");
    ft_rev_int_tab(a,1); printf("%d\\n", a[0]);
    return 0;
}
''', b"54321\nok\n5\n")

    ex = Ex("C01", "ex08", "ft_sort_int_tab", "Objects", [], ["ft_sort_int_tab.c"])
    ex.add_sources({"ft_sort_int_tab.c": '''void ft_sort_int_tab(int *tab, int size)
{
    int i;
    int j;
    int t;
    i = 0;
    while (i < size)
    {
        j = i + 1;
        while (j < size)
        {
            if (tab[j] < tab[i])
            {
                t = tab[i];
                tab[i] = tab[j];
                tab[j] = t;
            }
            j++;
        }
        i++;
    }
}
'''})
    add_func(ex, "sort", '''#include <stdio.h>
void ft_sort_int_tab(int *tab, int size);
int main(void){
    int a[]={3,-1,3,0,2}; int i=0; ft_sort_int_tab(a,5);
    while(i<5){printf("%d,", a[i]); i++;}
    printf("\\n");
    ft_sort_int_tab(a,0);
    return 0;
}
''', b"-1,0,2,3,3,\n")


def pred_c(name: str, cond: str) -> str:
    return f'''int {name}(char *str)
{{
    int i;
    i = 0;
    while (str[i])
    {{
        if (!({cond}))
            return (0);
        i++;
    }}
    return (1);
}}
'''


def build_c02(Ex, add_func):
    specs = [
        ("ex02", "ft_str_is_alpha", "(str[i] >= 'a' && str[i] <= 'z') || (str[i] >= 'A' && str[i] <= 'Z')",
         [(" ", 1), ("abcXYZ", 1), ("a b", 0), ("a1", 0)]),
        ("ex03", "ft_str_is_numeric", "str[i] >= '0' && str[i] <= '9'",
         [("", 1), ("012", 1), ("12a", 0), ("-1", 0)]),
        ("ex04", "ft_str_is_lowercase", "str[i] >= 'a' && str[i] <= 'z'",
         [("", 1), ("abc", 1), ("abC", 0), ("a1", 0)]),
        ("ex05", "ft_str_is_uppercase", "str[i] >= 'A' && str[i] <= 'Z'",
         [("", 1), ("ABC", 1), ("Ab", 0)]),
        ("ex06", "ft_str_is_printable", "str[i] >= 32 && str[i] <= 126",
         [("", 1), (" ~", 1), ("a\\n", 0)]),
    ]
    # fix first case empty string - I used (" ", 1) by mistake for alpha empty. Handle explicitly below.
    ex = Ex("C02", "ex00", "ft_strcpy", "Objects", [], ["ft_strcpy.c"])
    ex.add_sources({"ft_strcpy.c": '''char *ft_strcpy(char *dest, char *src)
{
    int i;
    i = 0;
    while (src[i])
    {
        dest[i] = src[i];
        i++;
    }
    dest[i] = 0;
    return (dest);
}
'''})
    add_func(ex, "cpy", '''#include <stdio.h>
char *ft_strcpy(char *d, char *s);
int main(void){
    char d[16]; char *r;
    r = ft_strcpy(d, "hi");
    printf("%s %d\\n", d, r == d);
    ft_strcpy(d, "");
    printf("[%s]\\n", d);
    return 0;
}
''', b"hi 1\n[]\n")

    ex = Ex("C02", "ex01", "ft_strncpy", "Objects", [], ["ft_strncpy.c"])
    ex.add_sources({"ft_strncpy.c": '''char *ft_strncpy(char *dest, char *src, unsigned int n)
{
    unsigned int i;
    i = 0;
    while (i < n && src[i])
    {
        dest[i] = src[i];
        i++;
    }
    while (i < n)
    {
        dest[i] = 0;
        i++;
    }
    return (dest);
}
'''})
    add_func(ex, "ncpy", '''#include <stdio.h>
char *ft_strncpy(char *d, char *s, unsigned int n);
int main(void){
    char d[8]; unsigned int i;
    ft_strncpy(d, "ab", 5);
    i = 0; while (i < 5) { printf("%d,", (int)d[i]); i++; }
    printf("\\n");
    ft_strncpy(d, "abcdef", 3);
    printf("%c%c%c\\n", d[0], d[1], d[2]);
    return 0;
}
''', b"97,98,0,0,0,\nabc\n")

    cases = {
        "ex02": ("ft_str_is_alpha", "(str[i]>='a'&&str[i]<='z')||(str[i]>='A'&&str[i]<='Z')", [("", 1), ("abcXYZ", 1), ("a b", 0), ("a1", 0)]),
        "ex03": ("ft_str_is_numeric", "str[i]>='0'&&str[i]<='9'", [("", 1), ("012", 1), ("12a", 0), ("-1", 0)]),
        "ex04": ("ft_str_is_lowercase", "str[i]>='a'&&str[i]<='z'", [("", 1), ("abc", 1), ("abC", 0)]),
        "ex05": ("ft_str_is_uppercase", "str[i]>='A'&&str[i]<='Z'", [("", 1), ("ABC", 1), ("Ab", 0)]),
        "ex06": ("ft_str_is_printable", "str[i]>=32&&str[i]<=126", [("", 1), (" ~!", 1)]),
    }
    for eid, (fn, cond, pairs) in cases.items():
        ex = Ex("C02", eid, fn, "Objects", [], [fn + ".c"])
        ex.add_sources({fn + ".c": pred_c(fn, cond)})
        lines = "\n".join(f'    printf("%d\\n", {fn}("{c_escape(s)}"));' for s, _ in pairs)
        main = f'#include <stdio.h>\nint {fn}(char *str);\nint main(void)\n{{\n{lines}\n    return 0;\n}}\n'
        expect = "".join(f"{v}\n" for _, v in pairs).encode()
        add_func(ex, "pred", main, expect)
        if eid == "ex06":
            add_func(ex, "nl", '''#include <stdio.h>
int ft_str_is_printable(char *str);
int main(void){
    char s[3];
    s[0] = 'a'; s[1] = 10; s[2] = 0;
    printf("%d\\n", ft_str_is_printable(s));
    s[1] = 127;
    printf("%d\\n", ft_str_is_printable(s));
    return 0;
}
''', b"0\n0\n")

    ex = Ex("C02", "ex07", "ft_strupcase", "Objects", [], ["ft_strupcase.c"])
    ex.add_sources({"ft_strupcase.c": '''char *ft_strupcase(char *str)
{
    int i;
    i = 0;
    while (str[i])
    {
        if (str[i] >= 'a' && str[i] <= 'z')
            str[i] -= 32;
        i++;
    }
    return (str);
}
'''})
    add_func(ex, "up", '''#include <stdio.h>
char *ft_strupcase(char *s);
int main(void){char s[]="abC 1z"; char *r=ft_strupcase(s); printf("%s %d\\n", s, r==s); char e[]=""; printf("[%s]\\n", ft_strupcase(e)); return 0;}
''', b"ABC 1Z 1\n[]\n")

    ex = Ex("C02", "ex08", "ft_strlowcase", "Objects", [], ["ft_strlowcase.c"])
    ex.add_sources({"ft_strlowcase.c": '''char *ft_strlowcase(char *str)
{
    int i;
    i = 0;
    while (str[i])
    {
        if (str[i] >= 'A' && str[i] <= 'Z')
            str[i] += 32;
        i++;
    }
    return (str);
}
'''})
    add_func(ex, "low", '''#include <stdio.h>
char *ft_strlowcase(char *s);
int main(void){char s[]="AbC 1Z"; printf("%s\\n", ft_strlowcase(s)); return 0;}
''', b"abc 1z\n")

    ex = Ex("C02", "ex09", "ft_strcapitalize", "Objects", [], ["ft_strcapitalize.c"])
    ex.add_sources({"ft_strcapitalize.c": '''int alnum(char c)
{
    if (c >= 'a' && c <= 'z') return (1);
    if (c >= 'A' && c <= 'Z') return (1);
    if (c >= '0' && c <= '9') return (1);
    return (0);
}
char *ft_strcapitalize(char *str)
{
    int i;
    int nw;
    i = 0;
    nw = 1;
    while (str[i])
    {
        if (str[i] >= 'A' && str[i] <= 'Z')
            str[i] += 32;
        if (nw && str[i] >= 'a' && str[i] <= 'z')
            str[i] -= 32;
        nw = !alnum(str[i]);
        i++;
    }
    return (str);
}
'''})
    cap = "Salut, Comment Tu Vas ? 42mots Quarante-Deux; Cinquante+Et+Un"
    add_func(ex, "cap", '''#include <stdio.h>
char *ft_strcapitalize(char *s);
int main(void){
    char s[] = "salut, comment tu vas ? 42mots quarante-deux; cinquante+et+un";
    printf("%s\\n", ft_strcapitalize(s));
    char t[] = "a";
    printf("%s\\n", ft_strcapitalize(t));
    char u[] = "";
    printf("[%s]\\n", ft_strcapitalize(u));
    return 0;
}
''', (cap + "\nA\n[]\n").encode())

    ex = Ex("C02", "ex10", "ft_strlcpy", "Objects", [], ["ft_strlcpy.c"])
    ex.add_sources({"ft_strlcpy.c": '''unsigned int ft_strlcpy(char *dest, char *src, unsigned int size)
{
    unsigned int i;
    unsigned int n;
    n = 0;
    while (src[n])
        n++;
    if (size == 0)
        return (n);
    i = 0;
    while (src[i] && i + 1 < size)
    {
        dest[i] = src[i];
        i++;
    }
    dest[i] = 0;
    return (n);
}
'''})
    add_func(ex, "lcpy", '''#include <stdio.h>
unsigned int ft_strlcpy(char *d, char *s, unsigned int n);
int main(void){
    char d[8]; unsigned int r;
    r = ft_strlcpy(d, "hello", 8);
    printf("%u [%s]\\n", r, d);
    r = ft_strlcpy(d, "hello", 3);
    printf("%u [%s]\\n", r, d);
    r = ft_strlcpy(d, "ab", 0);
    printf("%u\\n", r);
    return 0;
}
''', b"5 [hello]\n5 [he]\n2\n")

    ex = Ex("C02", "ex11", "ft_putstr_non_printable", "Objects", ["write"], ["ft_putstr_non_printable.c"])
    ex.add_sources({"ft_putstr_non_printable.c": r'''#include <unistd.h>
void ft_putstr_non_printable(char *str)
{
    char *hex;
    hex = "0123456789abcdef";
    while (*str)
    {
        unsigned char c;
        c = (unsigned char)*str;
        if (c >= 32 && c <= 126)
            write(1, str, 1);
        else
        {
            char o[3];
            o[0] = '\\';
            o[1] = hex[c >> 4];
            o[2] = hex[c & 15];
            write(1, o, 3);
        }
        str++;
    }
}
'''})
    add_func(ex, "np", r'''void ft_putstr_non_printable(char *s);
int main(void){
    char s[4];
    s[0] = 'a'; s[1] = 10; s[2] = 127; s[3] = 0;
    ft_putstr_non_printable(s);
    ft_putstr_non_printable("");
    return 0;
}
''', b"a\\0a\\7f")
    from build_suite_more import memory_exercise
    memory_exercise(Ex, add_func)
