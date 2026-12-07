"""More edge cases for exercises that still had a single input batch.

Expected output is checked by compiling the reference solution.
"""
from __future__ import annotations


def base_ok(base: str) -> int:
    if len(base) < 2:
        return 0
    seen = set()
    for ch in base:
        o = ord(ch)
        if ch in "+-" or ch == " " or 9 <= o <= 13 or ch in seen:
            return 0
        seen.add(ch)
    return len(base)


def py_convert(nbr: str | None, base_from: str, base_to: str) -> str | None:
    if nbr is None:
        return None
    fr = base_ok(base_from)
    to = base_ok(base_to)
    if not fr or not to:
        return None
    i = 0
    while i < len(nbr) and (nbr[i] == " " or 9 <= ord(nbr[i]) <= 13):
        i += 1
    sign = 1
    while i < len(nbr) and nbr[i] in "+-":
        if nbr[i] == "-":
            sign = -sign
        i += 1
    n = 0
    while i < len(nbr) and nbr[i] in base_from:
        n = n * fr + base_from.index(nbr[i])
        i += 1
    n *= sign
    neg = n < 0
    v = -n if neg else n
    if v == 0:
        digits = [base_to[0]]
    else:
        digits = []
        while v:
            digits.append(base_to[v % to])
            v //= to
    return ("-" if neg else "") + "".join(reversed(digits))


def py_strlcat(dest: str, src: str, size: int) -> tuple[int, str]:
    d = 0
    while d < size and d < len(dest):
        d += 1
    if d == size:
        return d + len(src), dest
    out = list(dest)
    i = 0
    while i < len(src) and d + i + 1 < size:
        idx = d + i
        if idx < len(out):
            out[idx] = src[i]
        else:
            out.append(src[i])
        i += 1
    idx = d + i
    if idx < len(out):
        out = out[:idx]
    return d + len(src), "".join(out)


def cstr(s: str) -> str:
    out = ['"']
    for ch in s:
        o = ord(ch)
        if ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\t":
            out.append("\\t")
        elif 32 <= o < 127:
            out.append(ch)
        else:
            out.append(f"\\{o:03o}")
    out.append('"')
    return "".join(out)


LIST = r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }
'''

BT = r'''#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n = malloc(sizeof(*n)); n->item = it; n->left = l; n->right = r; return n; }
__attribute__((unused)) static void free_tree(t_btree *n){ if (!n) return; free_tree(n->left); free_tree(n->right); free(n); }
'''


def expand_more(exercises, add_func) -> None:
    from build_suite_c04 import STOCK
    from build_suite_c11 import BTREE_CREATE, CREATE

    # Lock the base converter against the cases already in the original suite.
    assert py_convert("  --101010", "01", "0123456789") == "42"
    assert py_convert("-ff", "0123456789abcdef", "0123456789") == "-255"
    assert py_convert("0", "0123456789", "01") == "0"
    assert py_convert("42", "0123456789", "0") is None
    assert py_convert("-2147483648", "0123456789", "0123456789") == "-2147483648"
    assert py_convert("10", "0123456789", "poneyvif") == "on"

    by = {(e.module, e.eid): e for e in exercises}

    def fx(module: str, eid: str):
        return by[(module, eid)]

    def batch(ex, name: str, src: str, expect: bytes, n: int, **kw) -> None:
        add_func(ex, name, src, expect, **kw)
        ex.tests[-1]["inputs"] = n

    def go(module, eid, src, expect: bytes, n: int, **kw) -> None:
        batch(fx(module, eid), "edge", src, expect, n, **kw)

    # --- C03 strlcat ---
    cats = [
        ("hello", "!", 10),
        ("ab", "xyz", 0),
        ("abcd", "Z", 4),
        ("", "hi", 4),
        ("a", "", 8),
        ("ab", "cdef", 5),
        ("xy", "z", 3),
        ("hi", "!", 3),
        ("", "", 1),
        ("cat", "dog", 16),
    ]
    body = ""
    lines = []
    for i, (dest, src, size) in enumerate(cats):
        ret, shown = py_strlcat(dest, src, size)
        body += (
            f"    char b{i}[32] = {cstr(dest)};"
            f" printf(\"%u [%s]\\n\", ft_strlcat(b{i}, {cstr(src)}, {size}), b{i});\n"
        )
        lines.append(f"{ret} [{shown}]")
    go(
        "C03",
        "ex05",
        "#include <stdio.h>\nunsigned int ft_strlcat(char *d, char *s, unsigned int n);\nint main(void){\n"
        + body
        + "return 0;}\n",
        ("\n".join(lines) + "\n").encode(),
        len(cats),
    )

    # --- C07 convert_base ---
    conv = [
        ("1010", "01", "0123456789"),
        ("  +ff", "0123456789abcdef", "01"),
        ("0", "01", "0123456789abcdef"),
        ("", "01", "01"),
        ("42", "0123456789", "+01"),
        ("42", "0123456789", "00"),
        ("  ---10", "01", "0123456789"),
        ("zz", "0123456789abcdef", "0123456789"),
        ("10", "0123456789", "poneyvif"),
        ("\t2", "0123456789", "01"),
    ]
    body = ""
    lines = []
    for nbr, frm, to in conv:
        body += f"    show(ft_convert_base({cstr(nbr)}, {cstr(frm)}, {cstr(to)}));\n"
        got = py_convert(nbr, frm, to)
        lines.append("NULL" if got is None else got)
    body += '    show(ft_convert_base(0, "01", "01"));\n'
    lines.append("NULL")
    src = """#include <stdio.h>
#include <stdlib.h>
char *ft_convert_base(char *nbr, char *from, char *to);
static void show(char *s){ if (!s) printf("NULL\\n"); else { printf("%s\\n", s); free(s); } }
int main(void){
""" + body + "return 0;}\n"
    go("C07", "ex04", src, ("\n".join(lines) + "\n").encode(), len(lines))

    # --- C08 stock ---
    go(
        "C08",
        "ex04",
        r'''#include "ft_stock_str.h"
#include <stdio.h>
#include <stdlib.h>
struct s_stock_str *ft_strs_to_tab(int ac, char **av);
int main(void){
    char *av[] = {"hello", "x"};
    t_stock_str *z = ft_strs_to_tab(0, av);
    printf("%d\n", z && z[0].str == 0);
    free(z);
    char *one[] = {"x"};
    t_stock_str *t = ft_strs_to_tab(1, one);
    printf("%d [%s] [%s] %d %d\n", t[0].size, t[0].str, t[0].copy, t[0].str == one[0], t[1].str == 0);
    t[0].copy[0] = 'Q';
    printf("%s\n", one[0]);
    free(t[0].copy);
    free(t);
    return 0;
}
''',
        b"1\n1 [x] [x] 1 1\nx\n",
        2,
        headers={"ft_stock_str.h": STOCK},
    )
    go(
        "C08",
        "ex05",
        r'''#include "ft_stock_str.h"
#include <stdio.h>
void ft_show_tab(struct s_stock_str *par);
int main(void){
    char hi[] = "hi";
    char HI[] = "HI";
    t_stock_str neg[2];
    neg[0].size = -42; neg[0].str = hi; neg[0].copy = HI;
    neg[1].str = 0;
    ft_show_tab(neg);
    t_stock_str none[1];
    none[0].str = 0;
    ft_show_tab(none);
    printf("END\n");
    fflush(stdout);
    char s[] = "abcd";
    char c[] = "copy";
    t_stock_str big[2];
    big[0].size = 100; big[0].str = s; big[0].copy = c;
    big[1].str = 0;
    ft_show_tab(big);
    return 0;
}
''',
        b"hi\n-42\nHI\nEND\nabcd\n100\ncopy\n",
        3,
        headers={"ft_stock_str.h": STOCK},
    )

    # --- C11 function pointers and advanced sort ---
    go(
        "C11",
        "ex00",
        r'''#include <stdio.h>
void ft_foreach(int *tab, int length, void (*f)(int));
static void show(int n){ printf("%d ", n); }
int main(void){
    int a[] = {0, -5, 8};
    ft_foreach(a, 3, show);
    printf("\n");
    ft_foreach(a, 0, show);
    printf("E\n");
    return 0;
}
''',
        b"0 -5 8 \nE\n",
        2,
    )
    go(
        "C11",
        "ex01",
        r'''#include <stdio.h>
#include <stdlib.h>
int *ft_map(int *tab, int length, int (*f)(int));
static int twice(int n){ return n * 2; }
int main(void){
    int a[] = {0, 7, -3};
    int *r = ft_map(a, 3, twice);
    printf("%d %d %d\n", r[0], r[1], r[2]);
    free(r);
    int b[] = {4};
    r = ft_map(b, 1, twice);
    printf("%d\n", r[0]);
    free(r);
    return 0;
}
''',
        b"0 14 -6\n8\n",
        2,
    )
    go(
        "C11",
        "ex02",
        r'''#include <stdio.h>
int ft_any(char **tab, int (*f)(char *));
static int has_a(char *s){ int i=0; while(s[i]){ if(s[i]=='a') return 1; i++; } return 0; }
int main(void){
    char *t[] = {"a", "b", 0};
    char *u[] = {"b", "xa", 0};
    char *v[] = {"", "", 0};
    char *w[] = {"b", "b", "a", 0};
    printf("%d\n%d\n%d\n%d\n", ft_any(t, has_a), ft_any(u, has_a), ft_any(v, has_a), ft_any(w, has_a));
    return 0;
}
''',
        b"1\n1\n0\n1\n",
        4,
    )
    go(
        "C11",
        "ex03",
        r'''#include <stdio.h>
int ft_count_if(char **tab, int length, int (*f)(char *));
static int has_a(char *s){ int i=0; while(s[i]){ if(s[i]=='a') return 1; i++; } return 0; }
int main(void){
    char *t[] = {"a", "a", "a", "b"};
    printf("%d\n%d\n%d\n", ft_count_if(t, 4, has_a), ft_count_if(t, 2, has_a), ft_count_if(t + 3, 1, has_a));
    return 0;
}
''',
        b"3\n2\n0\n",
        3,
    )
    go(
        "C11",
        "ex07",
        r'''#include <stdio.h>
void ft_advanced_sort_string_tab(char **tab, int (*cmp)(char *, char *));
static int bylen(char *a, char *b){ int na=0, nb=0; while(a[na])na++; while(b[nb])nb++; return na - nb; }
static int rev(char *a, char *b){ int i=0; while(a[i] && a[i]==b[i]) i++; return (unsigned char)b[i] - (unsigned char)a[i]; }
int main(void){
    char *e[] = {0};
    ft_advanced_sort_string_tab(e, bylen);
    printf("empty\n");
    char *o[] = {"z", 0};
    ft_advanced_sort_string_tab(o, bylen);
    printf("%s\n", o[0]);
    char *t[] = {"bb", "aa", "c", 0};
    ft_advanced_sort_string_tab(t, bylen);
    printf("%s %s %s\n", t[0], t[1], t[2]);
    char *r[] = {"a", "c", "b", 0};
    ft_advanced_sort_string_tab(r, rev);
    printf("%s %s %s\n", r[0], r[1], r[2]);
    return 0;
}
''',
        b"empty\nz\nc bb aa\nc b a\n",
        4,
    )

    # --- C12 ---
    go(
        "C12",
        "ex00",
        LIST
        + r'''
t_list *ft_create_elem(void *data);
int main(void){
    t_list *a = ft_create_elem(0);
    t_list *b = ft_create_elem("z");
    printf("%d %d\n", a->data == 0, a->next == 0);
    printf("%s %d\n", (char *)b->data, b->next == 0);
    free(a); free(b);
    return 0;
}
''',
        b"1 1\nz 1\n",
        2,
    )
    go(
        "C12",
        "ex01",
        LIST
        + r'''
void ft_list_push_front(t_list **begin, void *data);
int main(void){
    t_list *h = 0;
    ft_list_push_front(&h, "c");
    ft_list_push_front(&h, "b");
    ft_list_push_front(&h, "a");
    printf("%s %s %s %d\n", (char *)h->data, (char *)h->next->data, (char *)h->next->next->data, h->next->next->next == 0);
    fr(h);
    h = mk("tail", 0);
    ft_list_push_front(&h, "head");
    printf("%s %s %d\n", (char *)h->data, (char *)h->next->data, h->next->next == 0);
    fr(h);
    return 0;
}
''',
        b"a b c 1\nhead tail 1\n",
        2,
        support=CREATE,
    )
    go(
        "C12",
        "ex02",
        LIST
        + r'''
int ft_list_size(t_list *begin);
int main(void){
    t_list *a = mk("a", 0);
    t_list *b = mk("a", mk("b", mk("c", 0)));
    printf("%d\n%d\n", ft_list_size(a), ft_list_size(b));
    fr(a); fr(b);
    return 0;
}
''',
        b"1\n3\n",
        2,
    )
    go(
        "C12",
        "ex03",
        LIST
        + r'''
t_list *ft_list_last(t_list *begin);
int main(void){
    t_list *a = mk("only", 0);
    t_list *b = mk("a", mk("b", mk("c", 0)));
    printf("%s\n%s\n", (char *)ft_list_last(a)->data, (char *)ft_list_last(b)->data);
    fr(a); fr(b);
    return 0;
}
''',
        b"only\nc\n",
        2,
    )
    go(
        "C12",
        "ex04",
        LIST
        + r'''
void ft_list_push_back(t_list **begin, void *data);
int main(void){
    t_list *h = 0;
    ft_list_push_back(&h, "a");
    ft_list_push_back(&h, "b");
    ft_list_push_back(&h, "c");
    printf("%s %s %s %d\n", (char *)h->data, (char *)h->next->data, (char *)h->next->next->data, h->next->next->next == 0);
    fr(h);
    h = mk("z", 0);
    ft_list_push_back(&h, "y");
    printf("%s %s %d\n", (char *)h->data, (char *)h->next->data, h->next->next == 0);
    fr(h);
    return 0;
}
''',
        b"a b c 1\nz y 1\n",
        2,
        support=CREATE,
    )
    go(
        "C12",
        "ex05",
        LIST
        + r'''
t_list *ft_list_push_strs(int size, char **strs);
int main(void){
    char *s[] = {"only", "mid", "head"};
    t_list *h = ft_list_push_strs(0, s);
    printf("%d\n", h == 0);
    h = ft_list_push_strs(1, s);
    printf("%s %d\n", (char *)h->data, h->next == 0);
    fr(h);
    h = ft_list_push_strs(3, s);
    printf("%s %s %s %d\n", (char *)h->data, (char *)h->next->data, (char *)h->next->next->data, h->next->next->next == 0);
    fr(h);
    return 0;
}
''',
        b"1\nonly 1\nhead mid only 1\n",
        3,
        support=CREATE,
    )
    go(
        "C12",
        "ex06",
        LIST
        + r'''
void ft_list_clear(t_list *begin, void (*free_fct)(void *));
static int hits;
static void freef(void *p){ (void)p; hits++; }
int main(void){
    hits = 0;
    ft_list_clear(0, freef);
    printf("%d\n", hits);
    hits = 0;
    t_list *h = mk("a", 0);
    ft_list_clear(h, freef);
    printf("%d\n", hits);
    hits = 0;
    h = mk("a", mk("b", mk("c", 0)));
    ft_list_clear(h, freef);
    printf("%d\n", hits);
    return 0;
}
''',
        b"0\n1\n3\n",
        3,
    )
    go(
        "C12",
        "ex07",
        LIST
        + r'''
t_list *ft_list_at(t_list *begin, unsigned int nbr);
int main(void){
    t_list *h = mk("a", mk("b", mk("c", 0)));
    printf("%s\n%s\n%d\n%d\n", (char *)ft_list_at(h, 0)->data, (char *)ft_list_at(h, 2)->data, ft_list_at(h, 3) == 0, ft_list_at(0, 0) == 0);
    fr(h);
    return 0;
}
''',
        b"a\nc\n1\n1\n",
        4,
    )
    go(
        "C12",
        "ex08",
        LIST
        + r'''
void ft_list_reverse(t_list **begin);
int main(void){
    t_list *h = 0;
    ft_list_reverse(&h);
    printf("%d\n", h == 0);
    h = mk("a", 0);
    ft_list_reverse(&h);
    printf("%s %d\n", (char *)h->data, h->next == 0);
    fr(h);
    h = mk("a", mk("b", 0));
    ft_list_reverse(&h);
    printf("%s %s %d\n", (char *)h->data, (char *)h->next->data, h->next->next == 0);
    fr(h);
    return 0;
}
''',
        b"1\na 1\nb a 1\n",
        3,
    )
    go(
        "C12",
        "ex09",
        LIST
        + r'''
void ft_list_foreach(t_list *begin, void (*f)(void *));
static void show(void *p){ printf("%s", (char *)p); }
int main(void){
    ft_list_foreach(0, show);
    printf("E\n");
    t_list *h = mk("a", 0);
    ft_list_foreach(h, show);
    printf("\n");
    fr(h);
    h = mk("x", mk("y", mk("z", 0)));
    ft_list_foreach(h, show);
    printf("\n");
    fr(h);
    return 0;
}
''',
        b"E\na\nxyz\n",
        3,
    )
    go(
        "C12",
        "ex10",
        LIST
        + r'''
void ft_list_foreach_if(t_list *begin, void (*f)(void *), void *data_ref, int (*cmp)());
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static void show(void *p){ printf("%s", (char *)p); }
int main(void){
    ft_list_foreach_if(0, show, "a", cmp);
    printf("E\n");
    t_list *h = mk("b", mk("c", 0));
    ft_list_foreach_if(h, show, "a", cmp);
    printf("N\n");
    fr(h);
    h = mk("a", mk("a", 0));
    ft_list_foreach_if(h, show, "a", cmp);
    printf("\n");
    fr(h);
    return 0;
}
''',
        b"E\nN\naa\n",
        3,
    )
    go(
        "C12",
        "ex11",
        LIST
        + r'''
t_list *ft_list_find(t_list *begin, void *data_ref, int (*cmp)());
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    printf("%d\n", ft_list_find(0, "a", cmp) == 0);
    t_list *h = mk("a", mk("b", mk("a", 0)));
    printf("%d\n%s\n%d\n", ft_list_find(h, "a", cmp) == h, (char *)ft_list_find(h, "b", cmp)->data, ft_list_find(h, "z", cmp) == 0);
    fr(h);
    return 0;
}
''',
        b"1\n1\nb\n1\n",
        4,
    )
    go(
        "C12",
        "ex12",
        LIST
        + r'''
void ft_list_remove_if(t_list **begin, void *data_ref, int (*cmp)(), void (*free_fct)(void *));
static int hits;
static void freef(void *p){ (void)p; hits++; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_list *h = 0;
    hits = 0;
    ft_list_remove_if(&h, "a", cmp, freef);
    printf("%d %d\n", hits, h == 0);
    hits = 0;
    h = mk("b", mk("c", 0));
    ft_list_remove_if(&h, "a", cmp, freef);
    printf("%d %s %s\n", hits, (char *)h->data, (char *)h->next->data);
    fr(h);
    hits = 0;
    h = mk("a", mk("b", 0));
    ft_list_remove_if(&h, "a", cmp, freef);
    printf("%d %s %d\n", hits, (char *)h->data, h->next == 0);
    fr(h);
    hits = 0;
    h = mk("a", mk("a", 0));
    ft_list_remove_if(&h, "a", cmp, freef);
    printf("%d %d\n", hits, h == 0);
    hits = 0;
    h = mk("b", mk("a", mk("c", 0)));
    ft_list_remove_if(&h, "a", cmp, freef);
    printf("%d %s %s %d\n", hits, (char *)h->data, (char *)h->next->data, h->next->next == 0);
    fr(h);
    return 0;
}
''',
        b"0 1\n0 b c\n1 b 1\n2 1\n1 b c 1\n",
        5,
    )
    go(
        "C12",
        "ex13",
        LIST
        + r'''
void ft_list_merge(t_list **a, t_list *b);
int main(void){
    t_list *a = mk("a", 0);
    ft_list_merge(&a, 0);
    printf("%s %d\n", (char *)a->data, a->next == 0);
    fr(a);
    t_list *b = 0;
    t_list *c = mk("z", mk("y", 0));
    ft_list_merge(&b, c);
    printf("%s %s %d\n", (char *)b->data, (char *)b->next->data, b->next->next == 0);
    fr(b);
    return 0;
}
''',
        b"a 1\nz y 1\n",
        2,
    )
    go(
        "C12",
        "ex14",
        LIST
        + r'''
void ft_list_sort(t_list **begin, int (*cmp)());
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_list *h = 0;
    ft_list_sort(&h, cmp);
    printf("%d\n", h == 0);
    h = mk("q", 0);
    t_list *head = h;
    ft_list_sort(&h, cmp);
    printf("%d %s\n", head == h, (char *)h->data);
    fr(h);
    h = mk("b", mk("b", mk("a", 0)));
    head = h;
    ft_list_sort(&h, cmp);
    printf("%d %s %s %s\n", head == h, (char *)h->data, (char *)h->next->data, (char *)h->next->next->data);
    fr(h);
    h = mk("a", mk("b", mk("c", 0)));
    ft_list_sort(&h, cmp);
    printf("%s %s %s\n", (char *)h->data, (char *)h->next->data, (char *)h->next->next->data);
    fr(h);
    return 0;
}
''',
        b"1\n1 q\n1 a b b\na b c\n",
        4,
    )
    go(
        "C12",
        "ex15",
        LIST
        + r'''
void ft_list_reverse_fun(t_list *begin);
int main(void){
    ft_list_reverse_fun(0);
    printf("E\n");
    t_list *h = mk("a", 0);
    t_list *head = h;
    ft_list_reverse_fun(h);
    printf("%d %s %d\n", head == h, (char *)h->data, h->next == 0);
    fr(h);
    h = mk("a", mk("b", 0));
    head = h;
    ft_list_reverse_fun(h);
    printf("%d %s %s\n", head == h, (char *)h->data, (char *)h->next->data);
    fr(h);
    h = mk("a", mk("b", mk("c", mk("d", 0))));
    head = h;
    ft_list_reverse_fun(h);
    printf("%d %s %s %s %s\n", head == h, (char *)h->data, (char *)h->next->data, (char *)h->next->next->data, (char *)h->next->next->next->data);
    fr(h);
    return 0;
}
''',
        b"E\n1 a 1\n1 b a\n1 d c b a\n",
        4,
    )
    go(
        "C12",
        "ex16",
        LIST
        + r'''
void ft_sorted_list_insert(t_list **begin, void *data, int (*cmp)());
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static void show(t_list *h){ while (h){ printf("%s", (char *)h->data); h = h->next; if (h) printf(" "); } printf("\n"); }
int main(void){
    t_list *h = 0;
    ft_sorted_list_insert(&h, "b", cmp);
    ft_sorted_list_insert(&h, "b", cmp);
    ft_sorted_list_insert(&h, "a", cmp);
    ft_sorted_list_insert(&h, "c", cmp);
    show(h);
    fr(h);
    return 0;
}
''',
        b"a b b c\n",
        4,
        support=CREATE,
    )
    go(
        "C12",
        "ex17",
        LIST
        + r'''
void ft_sorted_list_merge(t_list **a, t_list *b, int (*cmp)());
static t_list *node(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static void show(t_list *h){ while (h){ printf("%s", (char *)h->data); h = h->next; if (h) printf(" "); } printf("\n"); }
int main(void){
    t_list *a = 0;
    t_list *b = node("c", node("a", 0));
    ft_sorted_list_merge(&a, b, cmp);
    show(a);
    fr(a);
    a = node("b", 0);
    ft_sorted_list_merge(&a, 0, cmp);
    printf("%s %d\n", (char *)a->data, a->next == 0);
    fr(a);
    a = node("a", node("c", 0));
    b = node("b", node("b", 0));
    ft_sorted_list_merge(&a, b, cmp);
    show(a);
    fr(a);
    return 0;
}
''',
        b"a c\nb 1\na b b c\n",
        3,
    )

    # --- C13 ---
    go(
        "C13",
        "ex00",
        BT
        + r'''
t_btree *btree_create_node(void *item);
int main(void){
    t_btree *n = btree_create_node(0);
    printf("%d %d %d\n", n->item == 0, n->left == 0, n->right == 0);
    free(n);
    return 0;
}
''',
        b"1 1 1\n",
        1,
    )
    walk = r'''
void FUNC(t_btree *root, void (*applyf)(void *));
static void show(void *p){ printf("%s", (char *)p); }
int main(void){
    t_btree *a = mk("a", 0, 0);
    FUNC(a, show);
    printf("\n");
    t_btree *c = mk("c", a, 0);
    FUNC(c, show);
    printf("\n");
    free(c); free(a);
    return 0;
}
'''
    go("C13", "ex01", BT + walk.replace("FUNC", "btree_apply_prefix"), b"a\nca\n", 2)
    go("C13", "ex02", BT + walk.replace("FUNC", "btree_apply_infix"), b"a\nac\n", 2)
    go("C13", "ex03", BT + walk.replace("FUNC", "btree_apply_suffix"), b"a\nac\n", 2)
    go(
        "C13",
        "ex04",
        BT
        + r'''
void btree_insert_data(t_btree **root, void *item, int (*cmpf)(void *, void *));
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_btree *r = 0;
    btree_insert_data(&r, "m", cmp);
    btree_insert_data(&r, "m", cmp);
    btree_insert_data(&r, "a", cmp);
    printf("%s %s %s %d\n", (char *)r->item, (char *)r->left->item, (char *)r->right->item, r->left->left == 0 && r->right->right == 0);
    free_tree(r);
    return 0;
}
''',
        b"m a m 1\n",
        3,
        support=BTREE_CREATE,
    )
    go(
        "C13",
        "ex05",
        BT
        + r'''
void *btree_search_item(t_btree *root, void *data_ref, int (*cmpf)(void *, void *));
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    printf("%d\n", btree_search_item(0, "a", cmp) == 0);
    t_btree *r = mk("m", mk("a", 0, 0), mk("z", 0, 0));
    printf("%d\n%d\n%d\n", btree_search_item(r, "a", cmp) == r->left->item, btree_search_item(r, "z", cmp) == r->right->item, btree_search_item(r, "q", cmp) == 0);
    free_tree(r);
    return 0;
}
''',
        b"1\n1\n1\n1\n",
        4,
    )
    go(
        "C13",
        "ex06",
        BT
        + r'''
int btree_level_count(t_btree *root);
int main(void){
    t_btree *a = mk("a", 0, 0);
    t_btree *b = mk("b", a, 0);
    t_btree *c = mk("c", b, 0);
    t_btree *x = mk("x", 0, 0);
    t_btree *r = mk("r", 0, x);
    printf("%d\n%d\n", btree_level_count(c), btree_level_count(r));
    free(a); free(b); free(c); free(x); free(r);
    return 0;
}
''',
        b"3\n2\n",
        2,
    )
    go(
        "C13",
        "ex07",
        BT
        + r'''
void btree_apply_by_level(t_btree *root, void (*applyf)(void *item, int current_level, int is_first_elem));
static void show(void *item, int level, int first){ printf("%d %d %s\n", level, first, (char *)item); }
int main(void){
    t_btree *a = mk("a", 0, 0);
    btree_apply_by_level(a, show);
    t_btree *x = mk("x", 0, 0);
    t_btree *r = mk("r", 0, x);
    btree_apply_by_level(r, show);
    free(a); free(x); free(r);
    return 0;
}
''',
        b"0 1 a\n0 1 r\n1 1 x\n",
        2,
    )
