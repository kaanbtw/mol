"""Extra edge-case inputs. Expected bytes are checked against the reference C."""
from __future__ import annotations

import itertools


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


def cdiv(a: int, b: int) -> int:
    q = abs(a) // abs(b)
    if (a < 0) != (b < 0):
        q = -q
    return q


def cmod(a: int, b: int) -> int:
    return a - cdiv(a, b) * b


def py_atoi(s: str) -> int:
    i = 0
    while i < len(s) and (s[i] == " " or 9 <= ord(s[i]) <= 13):
        i += 1
    sign = 1
    if i < len(s) and s[i] in "+-":
        if s[i] == "-":
            sign = -1
        i += 1
    n = 0
    while i < len(s) and s[i].isdigit():
        n = n * 10 + ord(s[i]) - 48
        i += 1
    return sign * n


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


def py_atoi_base(s: str, base: str) -> int:
    bl = base_ok(base)
    if not bl:
        return 0
    i = 0
    while i < len(s) and (s[i] == " " or 9 <= ord(s[i]) <= 13):
        i += 1
    sign = 1
    while i < len(s) and s[i] in "+-":
        if s[i] == "-":
            sign = -sign
        i += 1
    n = 0
    while i < len(s) and s[i] in base:
        n = n * bl + base.index(s[i])
        i += 1
    return sign * n


def py_put_base(n: int, base: str) -> str:
    bl = base_ok(base)
    if not bl:
        return ""
    if n < 0:
        sign = "-"
        v = -n if n != -2147483648 else 2147483648
    else:
        sign = ""
        v = n
    digits = []
    if v == 0:
        digits = [base[0]]
    while v:
        digits.append(base[v % bl])
        v //= bl
    return sign + "".join(reversed(digits))


def py_split(s: str, charset: str) -> list[str]:
    if charset == "":
        return [s] if s else []
    seps = set(charset)
    out: list[str] = []
    cur: list[str] = []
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


def py_cap(s: str) -> str:
    out = []
    nw = True
    for ch in s:
        if "A" <= ch <= "Z":
            ch = chr(ord(ch) + 32)
        if nw and "a" <= ch <= "z":
            ch = chr(ord(ch) - 32)
        out.append(ch)
        o = ord(ch)
        alnum = ("a" <= ch <= "z") or ("A" <= ch <= "Z") or ("0" <= ch <= "9")
        nw = not alnum
        _ = o
    return "".join(out)


def py_join(size: int, strs: list[str], sep: str) -> str:
    if size <= 0:
        return ""
    return sep.join(strs[:size])


def expand(exercises, add_func, add_prog) -> None:
    by = {(e.module, e.eid): e for e in exercises}

    def fx(module: str, eid: str):
        return by[(module, eid)]

    def batch(ex, name: str, src: str, expect: bytes, n: int, **kw) -> None:
        add_func(ex, name, src, expect, **kw)
        ex.tests[-1]["inputs"] = n

    def lines_main(proto: str, body: str, includes: str = "#include <stdio.h>\n") -> str:
        return includes + proto + "\nint main(void)\n{\n" + body + "    return 0;\n}\n"

    # --- C00 ---
    nums = list(range(-40, 41)) + [
        -2147483648, -2147483647, -100000, -1000, -101, 99, 100, 999, 100000, 2147483647, 0
    ]
    # unique preserve order
    seen = set()
    put_nums = []
    for n in nums:
        if n not in seen:
            seen.add(n)
            put_nums.append(n)
    body = "".join(f'    ft_putnbr({n}); write(1, "\\n", 1);\n' for n in put_nums)
    batch(
        fx("C00", "ex07"),
        "edges",
        lines_main("void ft_putnbr(int n);\n", body, "#include <unistd.h>\n"),
        ("".join(f"{n}\n" for n in put_nums)).encode(),
        len(put_nums),
    )
    chars = list(range(0, 128))
    body = "".join(f"    one((char){c});\n" for c in chars)
    src = f'''#include <stdio.h>
#include <unistd.h>
void ft_putchar(char c);
static void one(char c)
{{
    int p[2];
    int saved;
    unsigned char b;
    pipe(p);
    saved = dup(1);
    dup2(p[1], 1);
    ft_putchar(c);
    dup2(saved, 1);
    close(saved);
    close(p[1]);
    if (read(p[0], &b, 1) != 1)
        b = 255;
    close(p[0]);
    printf("%d\\n", b);
}}
int main(void)
{{
{body}    return 0;
}}
'''
    batch(fx("C00", "ex00"), "bytes", src, ("".join(f"{c}\n" for c in chars)).encode(), len(chars))
    signs = [-2147483648, -2, -1, 0, 1, 2, 42, 2147483647]
    body = "".join(f"    ft_is_negative({n});\n" for n in signs)
    exp = "".join(("N" if n < 0 else "P") for n in signs).encode()
    batch(
        fx("C00", "ex04"),
        "signs2",
        "void ft_is_negative(int n);\nint main(void)\n{\n" + body + "    return 0;\n}\n",
        exp,
        len(signs),
    )
    from build_suite import comb_text

    for n in (3, 4, 5, 8):
        batch(
            fx("C00", "ex08"),
            f"n{n}",
            f"void ft_print_combn(int n);\nint main(void){{ft_print_combn({n});return 0;}}\n",
            comb_text(n).encode(),
            1,
        )

    # --- C01 ---
    pairs = [(0, 1), (5, 5), (-3, 9), (-1, 0), (2147483647, -2147483647)]
    body = ""
    exp_lines = []
    for i, (a, b) in enumerate(pairs):
        body += f"    int a{i}={a}, b{i}={b}; ft_swap(&a{i}, &b{i}); printf(\"%d %d\\n\", a{i}, b{i});\n"
        exp_lines.append(f"{b} {a}")
    batch(
        fx("C01", "ex02"),
        "more",
        lines_main("void ft_swap(int *a, int *b);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(pairs),
    )
    divs = [(10, 3), (10, -3), (-10, 3), (-10, -3), (0, 5), (7, 7), (-8, 3), (2147483647, 10), (-2147483647, -1)]
    body = ""
    exp_lines = []
    for i, (a, b) in enumerate(divs):
        body += f"    int d{i}, m{i}; ft_div_mod({a}, {b}, &d{i}, &m{i}); printf(\"%d %d\\n\", d{i}, m{i});\n"
        exp_lines.append(f"{cdiv(a, b)} {cmod(a, b)}")
    batch(
        fx("C01", "ex03"),
        "more",
        lines_main("void ft_div_mod(int a, int b, int *d, int *m);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(divs),
    )
    body = ""
    exp_lines = []
    for i, (a, b) in enumerate(divs):
        body += f"    int a{i}={a}, b{i}={b}; ft_ultimate_div_mod(&a{i}, &b{i}); printf(\"%d %d\\n\", a{i}, b{i});\n"
        exp_lines.append(f"{cdiv(a, b)} {cmod(a, b)}")
    batch(
        fx("C01", "ex04"),
        "more",
        lines_main("void ft_ultimate_div_mod(int *a, int *b);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(divs),
    )
    strs = ["", "a", "hello", " ", "0", "abc def", "x" * 50, "\t", "line"]
    body = "".join(f"    printf(\"%d\\n\", ft_strlen({cstr(s)}));\n" for s in strs)
    batch(
        fx("C01", "ex06"),
        "more",
        lines_main("int ft_strlen(char *s);\n", body),
        ("".join(f"{len(s)}\n" for s in strs)).encode(),
        len(strs),
    )
    # also the C04 copy
    batch(
        fx("C04", "ex00"),
        "more",
        lines_main("int ft_strlen(char *s);\n", body),
        ("".join(f"{len(s)}\n" for s in strs)).encode(),
        len(strs),
    )
    puts = ["", "A", "Hello", " ", "xyz"]
    body = "".join(f"    ft_putstr({cstr(s)}); write(1, \"\\n\", 1);\n" for s in puts)
    psrc = "#include <unistd.h>\nvoid ft_putstr(char *s);\nint main(void){\n" + body + "return 0;}\n"
    batch(fx("C01", "ex05"), "more", psrc, ("".join(s + "\n" for s in puts)).encode(), len(puts))
    batch(fx("C04", "ex01"), "more", psrc, ("".join(s + "\n" for s in puts)).encode(), len(puts))

    tabs = [
        [1],
        [2, 1],
        [3, 3, 3],
        [5, 4, 3, 2, 1],
        [0, -1, -2],
        [-5, 0, 5, -5],
        [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
    ]
    body = ""
    exp_lines = []
    for i, tab in enumerate(tabs):
        arr = ",".join(str(x) for x in tab)
        body += f"    int t{i}[]={{{arr}}}; ft_rev_int_tab(t{i}, {len(tab)}); "
        body += f"for (int k=0;k<{len(tab)};k++) printf(\"%d%s\", t{i}[k], k+1<{len(tab)}?\",\":\"\\n\");\n"
        exp_lines.append(",".join(str(x) for x in reversed(tab)))
    batch(
        fx("C01", "ex07"),
        "more",
        lines_main("void ft_rev_int_tab(int *tab, int size);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(tabs),
    )
    body = ""
    exp_lines = []
    for i, tab in enumerate(tabs):
        arr = ",".join(str(x) for x in tab)
        body += f"    int t{i}[]={{{arr}}}; ft_sort_int_tab(t{i}, {len(tab)}); "
        body += f"for (int k=0;k<{len(tab)};k++) printf(\"%d%s\", t{i}[k], k+1<{len(tab)}?\",\":\"\\n\");\n"
        exp_lines.append(",".join(str(x) for x in sorted(tab)))
    batch(
        fx("C01", "ex08"),
        "more",
        lines_main("void ft_sort_int_tab(int *tab, int size);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(tabs),
    )

    # --- C02 string ---
    copies = ["", "a", "hello", " ", "abc def", "Z" * 20]
    body = ""
    exp_lines = []
    for i, s in enumerate(copies):
        body += f"    char d{i}[64]; char *r{i}=ft_strcpy(d{i}, {cstr(s)}); printf(\"%s %d\\n\", d{i}, r{i}==d{i});\n"
        exp_lines.append(f"{s} 1")
    batch(
        fx("C02", "ex00"),
        "more",
        lines_main("char *ft_strcpy(char *d, char *s);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(copies),
    )

    def ncpy_expect(src: str, n: int) -> str:
        raw = src[:n]
        if len(src) < n:
            raw = src + "\0" * (n - len(src))
        # print with visible dots for NUL
        shown = "".join(ch if ch != "\0" else "." for ch in raw)
        return f"{n}:{shown}"

    ncases = [("hi", 5), ("hello", 2), ("hello", 5), ("ab", 0), ("abc", 1), ("", 3), ("xyz", 8)]
    body = ""
    exp_lines = []
    for i, (s, n) in enumerate(ncases):
        body += (
            f"    char d{i}[16]; int k{i}; for(k{i}=0;k{i}<16;k{i}++) d{i}[k{i}]='X';"
            f" ft_strncpy(d{i}, {cstr(s)}, {n}); printf(\"{n}:\");"
            f" for(k{i}=0;k{i}<{n};k{i}++) printf(\"%c\", d{i}[k{i}] ? d{i}[k{i}] : '.'); printf(\"\\n\");\n"
        )
        exp_lines.append(ncpy_expect(s, n))
    batch(
        fx("C02", "ex01"),
        "more",
        lines_main("char *ft_strncpy(char *d, char *s, unsigned int n);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(ncases),
    )

    preds = {
        ("C02", "ex02"): lambda s: s == "" or all(("a" <= c <= "z") or ("A" <= c <= "Z") for c in s),
        ("C02", "ex03"): lambda s: s == "" or all("0" <= c <= "9" for c in s),
        ("C02", "ex04"): lambda s: s == "" or all("a" <= c <= "z" for c in s),
        ("C02", "ex05"): lambda s: s == "" or all("A" <= c <= "Z" for c in s),
        ("C02", "ex06"): lambda s: s == "" or all(32 <= ord(c) <= 126 for c in s),
    }
    samples = ["", "a", "Z", "abcXYZ", "abc", "ABC", "a b", "a1", "012", "12a", "-1", " ", "abC", "Ab", " ~", "hello", "0"]
    names = {
        ("C02", "ex02"): "ft_str_is_alpha",
        ("C02", "ex03"): "ft_str_is_numeric",
        ("C02", "ex04"): "ft_str_is_lowercase",
        ("C02", "ex05"): "ft_str_is_uppercase",
        ("C02", "ex06"): "ft_str_is_printable",
    }
    for key, fn in names.items():
        pred = preds[key]
        body = "".join(f"    printf(\"%d\\n\", {fn}({cstr(s)}));\n" for s in samples)
        batch(
            fx(*key),
            "more",
            lines_main(f"int {fn}(char *s);\n", body),
            ("".join(("1\n" if pred(s) else "0\n") for s in samples)).encode(),
            len(samples),
        )

    ups = ["", "abc", "ABC", "aBc", "42", "a b", "xyz!"]
    body = ""
    exp_lines = []
    for i, s in enumerate(ups):
        body += f"    char s{i}[]={cstr(s)}; printf(\"%s\\n\", ft_strupcase(s{i}));\n"
        exp_lines.append(s.upper())
    batch(
        fx("C02", "ex07"),
        "more",
        lines_main("char *ft_strupcase(char *s);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(ups),
    )
    body = ""
    exp_lines = []
    for i, s in enumerate(ups):
        body += f"    char s{i}[]={cstr(s)}; printf(\"%s\\n\", ft_strlowcase(s{i}));\n"
        exp_lines.append(s.lower())
    batch(
        fx("C02", "ex08"),
        "more",
        lines_main("char *ft_strlowcase(char *s);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(ups),
    )
    caps = ["", "hello", "HELLO", "hELLo", "42mots", "a+b", " salut", "a  b", "9a"]
    body = ""
    exp_lines = []
    for i, s in enumerate(caps):
        body += f"    char s{i}[]={cstr(s)}; printf(\"%s\\n\", ft_strcapitalize(s{i}));\n"
        exp_lines.append(py_cap(s))
    batch(
        fx("C02", "ex09"),
        "more",
        lines_main("char *ft_strcapitalize(char *s);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(caps),
    )

    lcases = [("hello", 10), ("hello", 5), ("hello", 1), ("hello", 0), ("ab", 2), ("", 4), ("xyz", 3)]
    body = ""
    exp_lines = []
    for i, (s, n) in enumerate(lcases):
        body += (
            f"    char d{i}[16]; int k{i}; for(k{i}=0;k{i}<16;k{i}++) d{i}[k{i}]='Z';"
            f" unsigned int r{i}=ft_strlcpy(d{i}, {cstr(s)}, {n}); printf(\"%u \", r{i});"
            f" if ({n}==0) printf(\"NOW\\n\"); else printf(\"%s\\n\", d{i});\n"
        )
        if n == 0:
            shown = "NOW"
        else:
            take = s[: max(0, n - 1)]
            shown = take
        exp_lines.append(f"{len(s)} {shown}")
    batch(
        fx("C02", "ex10"),
        "more",
        lines_main("unsigned int ft_strlcpy(char *d, char *s, unsigned int n);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(lcases),
    )

    # --- C03 ---
    cmps = [("abc", "abc"), ("abc", "abd"), ("abd", "abc"), ("", ""), ("", "a"), ("a", ""), ("abc", "ab"), ("ab", "abc"), ("A", "a")]
    body = ""
    exp_lines = []
    for a, b in cmps:
        body += f"    printf(\"%d\\n\", sgn(ft_strcmp({cstr(a)}, {cstr(b)})));\n"
        diff = (ord(a[len(os) :]) if False else None)
        ia = 0
        while ia < len(a) and ia < len(b) and a[ia] == b[ia]:
            ia += 1
        ca = ord(a[ia]) if ia < len(a) else 0
        cb = ord(b[ia]) if ia < len(b) else 0
        sgn = (ca > cb) - (ca < cb)
        exp_lines.append(str(sgn))
    _ = diff
    csrc = '''#include <stdio.h>
int ft_strcmp(char *a, char *b);
static int sgn(int n){return n<0?-1:n>0?1:0;}
int main(void){
''' + body + "    return 0;\n}\n"
    # high bytes
    csrc = csrc.replace(
        "    return 0;\n}\n",
        '''    char hi[2]; char lo[2];
    hi[0]=(char)255; hi[1]=0; lo[0]=1; lo[1]=0;
    printf("%d\\n", sgn(ft_strcmp(hi, lo)));
    printf("%d\\n", sgn(ft_strcmp(lo, hi)));
    return 0;
}
''',
    )
    exp_lines += ["1", "-1"]
    batch(fx("C03", "ex00"), "more", csrc, ("\n".join(exp_lines) + "\n").encode(), len(exp_lines))

    ncmps = [("abc", "abd", 2), ("abc", "abd", 3), ("abc", "xyz", 0), ("ab", "abc", 3), ("abc", "abc", 10), ("a", "b", 1), ("", "a", 1), ("abc", "abc", 1)]
    body = ""
    exp_lines = []
    for a, b, n in ncmps:
        body += f"    printf(\"%d\\n\", sgn(ft_strncmp({cstr(a)}, {cstr(b)}, {n})));\n"
        if n == 0:
            sgn = 0
        else:
            ia = 0
            limit = n
            while ia + 1 < limit and ia < len(a) and ia < len(b) and a[ia] == b[ia] and a[ia] != "":
                ia += 1
            # match the C loop: while i+1 < n && s1[i] && equal
            ia = 0
            while ia + 1 < n and ia < len(a) and a[ia] and ia < len(b) and a[ia] == b[ia]:
                ia += 1
            ca = ord(a[ia]) if ia < len(a) else 0
            cb = ord(b[ia]) if ia < len(b) else 0
            sgn = (ca > cb) - (ca < cb)
        exp_lines.append(str(sgn))
    nsrc = '''#include <stdio.h>
int ft_strncmp(char *a, char *b, unsigned int n);
static int sgn(int n){return n<0?-1:n>0?1:0;}
int main(void){
''' + body + "    return 0;\n}\n"
    batch(fx("C03", "ex01"), "more", nsrc, ("\n".join(exp_lines) + "\n").encode(), len(exp_lines))

    cats = [("ab", "cd"), ("", "z"), ("hello", ""), ("x", "yz")]
    body = ""
    exp_lines = []
    for i, (a, b) in enumerate(cats):
        body += f"    char d{i}[32]={cstr(a)}; printf(\"%s\\n\", ft_strcat(d{i}, {cstr(b)}));\n"
        exp_lines.append(a + b)
    batch(
        fx("C03", "ex02"),
        "more",
        lines_main("char *ft_strcat(char *d, char *s);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(cats),
    )
    ncats = [("ab", "cdef", 2), ("ab", "Z", 0), ("", "hi", 1), ("xy", "z", 5), ("ab", "cd", 1)]
    body = ""
    exp_lines = []
    for i, (a, b, n) in enumerate(ncats):
        body += f"    char d{i}[32]={cstr(a)}; printf(\"%s\\n\", ft_strncat(d{i}, {cstr(b)}, {n}));\n"
        exp_lines.append(a + b[:n])
    batch(
        fx("C03", "ex03"),
        "more",
        lines_main("char *ft_strncat(char *d, char *s, unsigned int n);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(ncats),
    )
    finds = [("abcabc", "cab"), ("abcabc", ""), ("abcabc", "zz"), ("abcabc", "abcabc"), ("hello", "h"), ("hello", "o"), ("hello", "ell"), ("a", "aa")]
    body = ""
    exp_lines = []
    for s, f in finds:
        body += f"    {{ char *s={cstr(s)}; char *r=ft_strstr(s, {cstr(f)}); printf(\"%s\\n\", r?r:\"NULL\"); }}\n"
        if f == "":
            exp_lines.append(s)
        else:
            i = s.find(f)
            exp_lines.append(s[i:] if i >= 0 else "NULL")
    batch(
        fx("C03", "ex04"),
        "more",
        lines_main("char *ft_strstr(char *s, char *f);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(finds),
    )

    # --- C04 atoi / bases ---
    atois = [
        "42", "  42", "\t+42abc", "++42", "  -0012", "-2147483648", "2147483647",
        "", "  -", "+-12", " -+12", "   0", "000", "  +0x10", "\n\r 7", "-0", "+0", "  2147483646rest",
    ]
    body = "".join(f"    printf(\"%d\\n\", ft_atoi({cstr(s)}));\n" for s in atois)
    batch(
        fx("C04", "ex03"),
        "more",
        lines_main("int ft_atoi(char *s);\n", body),
        ("".join(f"{py_atoi(s)}\n" for s in atois)).encode(),
        len(atois),
    )
    bases = ["01", "0123456789", "0123456789ABCDEF", "poneyvif", "ab"]
    values = [0, 1, 2, 10, 42, 255, -1, -42, -2147483648, 2147483647]
    body = ""
    exp_lines = []
    for n in values:
        for b in bases:
            body += f'    ft_putnbr_base({n}, {cstr(b)}); write(1, "\\n", 1);\n'
            exp_lines.append(py_put_base(n, b))
    for bad in ["0", "a", "aba", "+1", "01 ", "a a"]:
        body += f'    ft_putnbr_base(5, {cstr(bad)}); write(1, "\\n", 1);\n'
        exp_lines.append(py_put_base(5, bad))
    batch(
        fx("C04", "ex04"),
        "more",
        "#include <unistd.h>\nvoid ft_putnbr_base(int n, char *b);\nint main(void){\n" + body + "return 0;}\n",
        ("\n".join(exp_lines) + "\n").encode(),
        len(exp_lines),
    )
    ab_cases = [
        ("101010", "01"),
        ("  --+-101010", "01"),
        ("ff", "0123456789abcdef"),
        ("42", "0"),
        ("bca", "abc"),
        ("-2147483648", "0123456789"),
        ("  +++7", "0123456789"),
        ("poney", "poneyvif"),
        ("  -+-+0", "01"),
        ("zz", "0123456789"),
        ("", "01"),
        ("  --", "01"),
    ]
    body = "".join(f"    printf(\"%d\\n\", ft_atoi_base({cstr(s)}, {cstr(b)}));\n" for s, b in ab_cases)
    batch(
        fx("C04", "ex05"),
        "more",
        lines_main("int ft_atoi_base(char *s, char *b);\n", body),
        ("".join(f"{py_atoi_base(s, b)}\n" for s, b in ab_cases)).encode(),
        len(ab_cases),
    )

    # --- C05 ---
    facts = [-3, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12]
    body = "".join(f"    printf(\"%d\\n\", ft_iterative_factorial({n}));\n" for n in facts)
    def fact(n):
        if n < 0:
            return 0
        r = 1
        for i in range(1, n + 1):
            r *= i
        return r
    batch(
        fx("C05", "ex00"),
        "more",
        lines_main("int ft_iterative_factorial(int n);\n", body),
        ("".join(f"{fact(n)}\n" for n in facts)).encode(),
        len(facts),
    )
    body = "".join(f"    printf(\"%d\\n\", ft_recursive_factorial({n}));\n" for n in facts)
    batch(
        fx("C05", "ex01"),
        "more",
        lines_main("int ft_recursive_factorial(int n);\n", body),
        ("".join(f"{fact(n)}\n" for n in facts)).encode(),
        len(facts),
    )
    powers = [(2, 0), (2, 1), (2, 10), (0, 0), (0, 5), (5, 0), (-2, 0), (-2, 1), (-2, 2), (-2, 3), (-2, 4), (3, 5), (1, -1), (-3, -2), (10, 3)]
    def pwr(nb, p):
        if p < 0:
            return 0
        r = 1
        for _ in range(p):
            r *= nb
        return r
    body = "".join(f"    printf(\"%d\\n\", ft_iterative_power({a}, {b}));\n" for a, b in powers)
    batch(
        fx("C05", "ex02"),
        "more",
        lines_main("int ft_iterative_power(int n, int p);\n", body),
        ("".join(f"{pwr(a, b)}\n" for a, b in powers)).encode(),
        len(powers),
    )
    body = "".join(f"    printf(\"%d\\n\", ft_recursive_power({a}, {b}));\n" for a, b in powers)
    batch(
        fx("C05", "ex03"),
        "more",
        lines_main("int ft_recursive_power(int n, int p);\n", body),
        ("".join(f"{pwr(a, b)}\n" for a, b in powers)).encode(),
        len(powers),
    )
    fibs = [-2, -1, 0, 1, 2, 3, 4, 5, 6, 8, 11, 15]
    def fib(n):
        if n < 0:
            return -1
        a, b = 0, 1
        for _ in range(n):
            a, b = b, a + b
        return a
    body = "".join(f"    printf(\"%d\\n\", ft_fibonacci({n}));\n" for n in fibs)
    batch(
        fx("C05", "ex04"),
        "more",
        lines_main("int ft_fibonacci(int n);\n", body),
        ("".join(f"{fib(n)}\n" for n in fibs)).encode(),
        len(fibs),
    )
    sq = [0, 1, 2, 3, 4, 8, 9, 15, 16, 24, 25, 100, 46339 * 46339, 2147395600, -1, -4, 2147395601 if False else 2147395599]
    def isqrt(n):
        if n <= 0:
            return 0
        i = 0
        while i <= 46340 and i * i <= n:
            if i * i == n:
                return i
            i += 1
        return 0
    body = "".join(f"    printf(\"%d\\n\", ft_sqrt({n}));\n" for n in sq)
    batch(
        fx("C05", "ex05"),
        "more",
        lines_main("int ft_sqrt(int n);\n", body),
        ("".join(f"{isqrt(n)}\n" for n in sq)).encode(),
        len(sq),
    )
    primes = [-5, 0, 1, 2, 3, 4, 9, 15, 17, 18, 19, 25, 97, 100, 121]
    def is_prime(n):
        if n < 2:
            return 0
        i = 2
        while i <= n // i:
            if n % i == 0:
                return 0
            i += 1
        return 1
    def next_prime(n):
        if n < 2:
            n = 2
        while not is_prime(n):
            n += 1
        return n
    body = "".join(f"    printf(\"%d\\n\", ft_is_prime({n}));\n" for n in primes)
    batch(
        fx("C05", "ex06"),
        "more",
        lines_main("int ft_is_prime(int n);\n", body),
        ("".join(f"{is_prime(n)}\n" for n in primes)).encode(),
        len(primes),
    )
    nxt = [-10, 0, 1, 2, 3, 8, 14, 20, 24, 90, 96]
    body = "".join(f"    printf(\"%d\\n\", ft_find_next_prime({n}));\n" for n in nxt)
    batch(
        fx("C05", "ex07"),
        "more",
        lines_main("int ft_find_next_prime(int n);\n", body),
        ("".join(f"{next_prime(n)}\n" for n in nxt)).encode(),
        len(nxt),
    )

    # --- C06 programs ---
    argsets = [
        [],
        ["a"],
        ["a", "b"],
        ["b", "a"],
        ["b", "a", "a", "c"],
        ["", "a"],
        ["10", "2", "1"],
        ["Z", "a", "A"],
        [" ", "a"],
        ["abc", "ab", "abcd"],
    ]
    for i, args in enumerate(argsets):
        add_prog(fx("C06", "ex01"), f"a{i}", args, b"", [], "lines")
        fx("C06", "ex01").tests[-1]["inputs"] = 1
        add_prog(fx("C06", "ex02"), f"a{i}", args, b"", [], "rev")
        fx("C06", "ex02").tests[-1]["inputs"] = 1
        add_prog(fx("C06", "ex03"), f"a{i}", args, b"", [], "sorted")
        fx("C06", "ex03").tests[-1]["inputs"] = 1

    # --- C07 ---
    dups = ["", "a", "hello", " ", "x" * 30, "0"]
    body = ""
    exp_lines = []
    for i, s in enumerate(dups):
        body += f"    char *p{i}=ft_strdup({cstr(s)}); printf(\"[%s]\\n\", p{i}); free(p{i});\n"
        exp_lines.append(f"[{s}]")
    batch(
        fx("C07", "ex00"),
        "more",
        lines_main("char *ft_strdup(char *s);\n", body, "#include <stdio.h>\n#include <stdlib.h>\n"),
        ("\n".join(exp_lines) + "\n").encode(),
        len(dups),
    )
    ranges = [(0, 3), (-2, 2), (5, 5), (3, 1), (-1, 0), (0, 1), (-5, -1), (10, 10), (2, 8)]
    body = ""
    exp_lines = []
    for i, (a, b) in enumerate(ranges):
        body += (
            f"    int *p{i}=ft_range({a}, {b});"
            f" if(!p{i}) printf(\"NULL\\n\"); else {{ int k; int n={b}-({a}); for(k=0;k<n;k++) printf(\"%d%s\", p{i}[k], k+1<n?\" \":\"\\n\"); free(p{i}); }}\n"
        )
        if a >= b:
            exp_lines.append("NULL")
        else:
            exp_lines.append(" ".join(str(x) for x in range(a, b)))
    batch(
        fx("C07", "ex01"),
        "more",
        lines_main("int *ft_range(int min, int max);\n", body, "#include <stdio.h>\n#include <stdlib.h>\n"),
        ("\n".join(exp_lines) + "\n").encode(),
        len(ranges),
    )
    body = ""
    exp_lines = []
    for i, (a, b) in enumerate(ranges):
        body += (
            f"    int *p{i}=0; int n{i}=ft_ultimate_range(&p{i}, {a}, {b});"
            f" printf(\"%d \", n{i}); if(!p{i}) printf(\"NULL\\n\"); else {{ int k; for(k=0;k<n{i};k++) printf(\"%d%s\", p{i}[k], k+1<n{i}?\" \":\"\\n\"); free(p{i}); }}\n"
        )
        if a >= b:
            exp_lines.append("0 NULL")
        else:
            exp_lines.append(f"{b-a} " + " ".join(str(x) for x in range(a, b)))
    batch(
        fx("C07", "ex02"),
        "more",
        lines_main("int ft_ultimate_range(int **r, int min, int max);\n", body, "#include <stdio.h>\n#include <stdlib.h>\n"),
        ("\n".join(exp_lines) + "\n").encode(),
        len(ranges),
    )
    joins = [
        (3, ["ab", "cd", "ef"], ","),
        (0, ["ab"], ","),
        (1, ["ab", "zz"], "x"),
        (2, ["", ""], "-"),
        (2, ["a", ""], ":"),
        (4, ["w", "x", "y", "z"], ""),
        (3, ["a", "b", "c"], "---"),
    ]
    body = ""
    exp_lines = []
    for i, (size, strs, sep) in enumerate(joins):
        arr = ", ".join(cstr(s) for s in strs)
        body += f"    char *a{i}[]={{{arr}}}; char *s{i}=ft_strjoin({size}, a{i}, {cstr(sep)}); printf(\"[%s]\\n\", s{i}); free(s{i});\n"
        exp_lines.append("[" + py_join(size, strs, sep) + "]")
    batch(
        fx("C07", "ex03"),
        "more",
        lines_main("char *ft_strjoin(int size, char **strs, char *sep);\n", body, "#include <stdio.h>\n#include <stdlib.h>\n"),
        ("\n".join(exp_lines) + "\n").encode(),
        len(joins),
    )
    splits = [
        ("a,b,,c", ","),
        ("", ","),
        ("abc", ""),
        (",,a,", ","),
        ("  x  y ", " "),
        ("a b\tc", " \t"),
        ("...", "."),
        ("a", ","),
        (",", ","),
        ("aa--bb--", "-"),
        ("xyz", "xyz"),
        (" hello ", " "),
    ]
    body = ""
    exp_lines = []
    for i, (s, cs) in enumerate(splits):
        body += (
            f"    {{ char **p=ft_split({cstr(s)}, {cstr(cs)}); int k=0;"
            f" while(p[k]){{ if(k) printf(\"|\"); printf(\"%s\", p[k]); free(p[k]); k++; }}"
            f" printf(\"#%d\\n\", k); free(p); }}\n"
        )
        parts = py_split(s, cs)
        exp_lines.append("|".join(parts) + f"#{len(parts)}")
    sp_src = lines_main("char **ft_split(char *s, char *cs);\n", body, "#include <stdio.h>\n#include <stdlib.h>\n")
    sp_exp = ("\n".join(exp_lines) + "\n").encode()
    batch(fx("C07", "ex05"), "more", sp_src, sp_exp, len(splits))
    batch(fx("C09", "ex02"), "more", sp_src, sp_exp, len(splits))

    # --- C08 macros ---
    abs_vals = [-42, -1, 0, 1, 5, 100, -2147483647, 2147483647]
    body = "".join(f"    {{ int n={v}; printf(\"%d\\n\", ABS(n)); }}\n" for v in abs_vals)
    batch(
        fx("C08", "ex02"),
        "more",
        '#include "ft_abs.h"\n#include <stdio.h>\nint main(void){\n' + body + "return 0;}\n",
        ("".join(f"{abs(v)}\n" for v in abs_vals)).encode(),
        len(abs_vals),
    )

    # --- C10 more program runs ---
    files = {
        "e": b"",
        "a": b"hello\n",
        "b": b"xyz",
        "c": b"hi\nhi\n",
        "d": bytes(range(33)),
        "r": b"0123456789abcdef" * 3 + b"short",
        "z": b"0123456789abcdef" * 2,
    }
    cat_sets = [["e"], ["a"], ["a", "b"], ["b", "a"], ["e", "a"], ["c"]]
    for i, args in enumerate(cat_sets):
        fix = [(name, files[name]) for name in args]
        add_prog(fx("C10", "ex01"), f"m{i}", args, b"", fix, "system", tool="cat")
        fx("C10", "ex01").tests[-1]["inputs"] = 1
    add_prog(fx("C10", "ex01"), "in2", [], b"", [], "system", tool="cat")
    fx("C10", "ex01").tests[-1]["inputs"] = 1
    # the previous call used empty stdin; add a couple of stdin payloads
    for i, data in enumerate([b"", b"a", b"hello\n", b"0123456789"]):
        add_prog(fx("C10", "ex01"), f"s{i}", [], data, [], "system", tool="cat")
        fx("C10", "ex01").tests[-1]["inputs"] = 1

    tail_specs = [
        (["-c", "1", "a"], ["a"]),
        (["-c", "6", "a"], ["a"]),
        (["-c", "+1", "a"], ["a"]),
        (["-c", "+6", "b"], ["b"]),
        (["-c", "0", "c"], ["c"]),
        (["-c", "3", "a", "b"], ["a", "b"]),
        (["-c", "+2", "a", "e", "b"], ["a", "e", "b"]),
        (["-c", "4", "d"], ["d"]),
        (["-c", "1", "e", "b"], ["e", "b"]),
        (["-c", "8", "c", "a"], ["c", "a"]),
    ]
    for i, (args, names) in enumerate(tail_specs):
        fix = [(name, files[name]) for name in names]
        add_prog(fx("C10", "ex02"), f"m{i}", args, b"", fix, "system", tool="tail")
        fx("C10", "ex02").tests[-1]["inputs"] = 1
    for i, data in enumerate([b"", b"abcdef", b"hi", b"0123456789abcdefEXTRA"]):
        add_prog(fx("C10", "ex02"), f"s{i}", ["-c", "5"], data, [], "system", tool="tail")
        fx("C10", "ex02").tests[-1]["inputs"] = 1

    hex_sets = [["e"], ["a"], ["d"], ["r"], ["z"], ["a", "b"], ["e", "a"], ["c"]]
    for i, names in enumerate(hex_sets):
        fix = [(name, files[name]) for name in names]
        add_prog(fx("C10", "ex03"), f"m{i}", ["-C", *names], b"", fix, "system", tool="hexdump")
        fx("C10", "ex03").tests[-1]["inputs"] = 1
    for i, data in enumerate([b"", b"h", b"hello\n", b"0123456789abcdef" * 2 + b"x"]):
        add_prog(fx("C10", "ex03"), f"s{i}", ["-C"], data, [], "system", tool="hexdump")
        fx("C10", "ex03").tests[-1]["inputs"] = 1

    # display file a few more payloads
    for i, blob in enumerate([b"", b"a", b"hello\nworld\n", b"\n"]):
        add_prog(fx("C10", "ex00"), f"m{i}", ["f"], b"", [("f", blob)], "text", blob)
        fx("C10", "ex00").tests[-1]["inputs"] = 1

    # --- C11 do-op and sorts ---
    doops = [
        (["1", "+", "2"], b"3\n"),
        (["5", "-", "8"], b"-3\n"),
        (["7", "*", "6"], b"42\n"),
        (["20", "/", "6"], b"3\n"),
        (["20", "%", "6"], b"2\n"),
        (["  +12", "+", " -3"], b"9\n"),
        (["--8", "*", "++2"], b"16\n"),
        (["-+5", "+", "1"], b"-4\n"),
        (["42abc", "-", "2x"], b"40\n"),
        (["1", "/", "0"], b"Stop : division by zero\n"),
        (["4", "%", "0"], b"Stop : modulo by zero\n"),
        (["1", "++", "2"], b"0\n"),
        (["1", "+"], b""),
        (["0", "*", "-5"], b"0\n"),
        (["-2147483648", "+", "-1"], b"-2147483649\n"),
    ]
    for i, (args, text) in enumerate(doops):
        add_prog(fx("C11", "ex05"), f"m{i}", args, b"", [], "text", text)
        fx("C11", "ex05").tests[-1]["inputs"] = 1

    sorts = [
        ["b", "a", "c"],
        ["a"],
        ["z", "y", "x", "w"],
        ["aa", "a", "aaa"],
        ["b", "b", "a"],
        ["10", "2", "1"],
    ]
    body = ""
    exp_lines = []
    for i, words in enumerate(sorts):
        arr = ", ".join(cstr(w) for w in words) + ", 0"
        body += f"    char *t{i}[]={{{arr}}}; ft_sort_string_tab(t{i}); "
        body += "printf(\""
        # print joined after sort in C
        body += f"%s" + (" %s" * (len(words) - 1)) + "\\n\", "
        idxs = ", ".join(f"t{i}[{k}]" for k in range(len(words)))
        body += idxs + ");\n"
        exp_lines.append(" ".join(sorted(words)))
    batch(
        fx("C11", "ex06"),
        "more",
        lines_main("void ft_sort_string_tab(char **tab);\n", body),
        ("\n".join(exp_lines) + "\n").encode(),
        len(sorts),
    )

    # is_sort more
    rows = [
        ([1, 2, 3], 1),
        ([3, 2, 1], 0),
        ([1, 1, 1], 1),
        ([1], 1),
        ([], 1),
        ([1, 3, 2, 4], 0),
        ([0, 2, 2, 9], 1),
        ([-2, -1, 0], 1),
        ([5, 4], 0),
    ]
    body = ""
    exp_lines = []
    for i, (row, _) in enumerate(rows):
        if not row:
            body += f"    printf(\"%d\\n\", ft_is_sort(0, 0, cmp));\n"
        else:
            arr = ",".join(str(x) for x in row)
            body += f"    int a{i}[]={{{arr}}}; printf(\"%d\\n\", ft_is_sort(a{i}, {len(row)}, cmp));\n"
        exp_lines.append("1" if _ else "0")
    isrc = '''#include <stdio.h>
int ft_is_sort(int *tab, int length, int (*f)(int, int));
static int cmp(int a, int b){return (a>b)-(a<b);}
int main(void){
''' + body + "return 0;}\n"
    batch(fx("C11", "ex04"), "more", isrc, ("\n".join(exp_lines) + "\n").encode(), len(rows))

    _ = itertools
