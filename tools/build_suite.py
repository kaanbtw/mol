#!/usr/bin/env python3
"""Generate reference solutions, test mains, expected output, and src/catalog_gen.rs.

Expected bytes are captured by compiling and running the reference sources in this
file. A few independent Python checks lock the subject rules (INT_MIN, combinations,
ten queens, split, atoi).
"""
from __future__ import annotations

import itertools
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REF = ROOT / "suite" / "reference"
MAINS = ROOT / "suite" / "mains"
EXP = ROOT / "suite" / "expected"
WRONG = ROOT / "suite" / "wrong"
CC = ["cc", "-Wall", "-Wextra", "-Werror", "-std=gnu17", "-Wno-deprecated-non-prototype"]

EXERCISES: list[dict] = []


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def run(cmd: list[str], cwd: Path, stdin: bytes = b"", timeout: float = 15) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=cwd, input=stdin, capture_output=True, timeout=timeout)


def must(proc: subprocess.CompletedProcess, what: str) -> None:
    if proc.returncode != 0:
        raise SystemExit(
            f"{what} failed ({proc.returncode})\nSTDOUT:\n{proc.stdout[:500]!r}\nSTDERR:\n{proc.stderr.decode()[:2000]}"
        )


def compile_objs(td: Path, sources: list[Path]) -> list[Path]:
    objs = []
    for i, src in enumerate(sources):
        obj = td / f"s{i}.o"
        proc = run(CC + ["-I", str(src.parent), "-c", str(src), "-o", str(obj)], td)
        must(proc, f"compile {src.name}")
        objs.append(obj)
    return objs


def link_and_run(td: Path, objs: list[Path], main: Path, args: list[str] | None = None, stdin: bytes = b"", includes: list[Path] | None = None, extra: list[str] | None = None) -> bytes:
    main_o = td / "main.o"
    inc = []
    for p in includes or []:
        inc += ["-I", str(p)]
    proc = run(CC + inc + ["-c", str(main), "-o", str(main_o)], td)
    must(proc, f"compile main {main.name}")
    exe = td / "exe"
    proc = run(CC + [str(main_o)] + [str(o) for o in objs] + (extra or []) + ["-o", str(exe)], td)
    must(proc, f"link {main.name}")
    proc = run([str(exe)] + (args or []), td, stdin=stdin)
    must(proc, f"run {main.name}")
    return proc.stdout


def rust_bytes(data: bytes) -> str:
    out = ['b"']
    for b in data:
        if b == ord('"') or b == ord("\\"):
            out.append("\\" + chr(b))
        elif b == ord("\n"):
            out.append("\\n")
        elif b == ord("\t"):
            out.append("\\t")
        elif b == ord("\r"):
            out.append("\\r")
        elif 32 <= b < 127:
            out.append(chr(b))
        else:
            out.append(f"\\x{b:02x}")
    out.append('"')
    return "".join(out)


class Ex:
    def __init__(self, module: str, eid: str, name: str, kind: str, allow: list[str], files: list[str], timeout: int = 2000, artifact: str = ""):
        self.module = module
        self.eid = eid
        self.name = name
        self.kind = kind
        self.allow = allow
        self.files = files
        self.timeout = timeout
        self.artifact = artifact
        self.tests: list[dict] = []
        self.dir = REF / module / eid
        # Headers the moulinette supplies itself (not part of the turn-in).
        self.provided: dict[str, str] = {}
        # Files the moulinette puts next to the turn-in before building (C09 ex01).
        self.tree: dict[str, str] = {}
        EXERCISES.append(self)

    def add_sources(self, mapping: dict[str, str]) -> None:
        for name, src in mapping.items():
            write(self.dir / name, src)

    def add_func(self, tname: str, main_src: str, expect: bytes | None = None, args: list[str] | None = None, includes: list[str] | None = None) -> None:
        main_path = MAINS / self.module / self.eid / f"{tname}.c"
        write(main_path, main_src)
        with tempfile.TemporaryDirectory(prefix="molgen-") as td:
            tdp = Path(td)
            sources = [self.dir / f for f in self.files if f.endswith(".c")]
            objs = compile_objs(tdp, sources) if sources else []
            incs = [self.dir]
            if includes:
                for i, text in enumerate(includes):
                    hp = tdp / f"h{i}"
                    # includes is list of header file names already next to the test via -I self.dir
                    pass
            got = link_and_run(tdp, objs, main_path, args=args, includes=[self.dir, tdp])
        if expect is not None and got != expect:
            raise SystemExit(f"{self.module}/{self.eid}/{tname}: expected {expect!r} got {got!r}")
        exp_path = EXP / self.module / self.eid / f"{tname}.txt"
        write(exp_path, got.decode())
        self.tests.append({"kind": "func", "name": tname, "main": main_path, "exp": exp_path, "args": args or []})

    def add_prog(self, tname: str, args: list[str], stdin: bytes, fixtures: list[tuple[str, bytes]], expect_kind: str, expect_text: bytes | None = None, arg0: str | None = None) -> None:
        with tempfile.TemporaryDirectory(prefix="molgenp-") as td:
            tdp = Path(td)
            for name, data in fixtures:
                p = tdp / name
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_bytes(data)
            sources = [self.dir / f for f in self.files if f.endswith(".c")]
            if self.kind == "Make":
                proc = run(["make"], self.dir)
                # make in the reference dir would pollute it. Copy first.
            exe = tdp / "prog"
            copied = tdp / "src"
            shutil.copytree(self.dir, copied)
            if self.kind == "Make":
                proc = run(["make"], copied, timeout=20)
                must(proc, f"make {self.module}/{self.eid}")
                exe = copied / self.artifact
            elif self.kind in ("LibScript", "LibMake"):
                pass
            else:
                objs = compile_objs(tdp, [copied / f for f in self.files if f.endswith(".c")])
                proc = run(CC + [str(o) for o in objs] + ["-o", str(exe)], tdp)
                must(proc, f"link prog {self.module}/{self.eid}")
            cmd = [str(exe)] + args
            proc = run(cmd, tdp, stdin=stdin)
            must(proc, f"run prog {self.module}/{self.eid}/{tname}")
            got = proc.stdout
        if expect_kind == "text":
            if got != expect_text:
                raise SystemExit(f"{self.module}/{self.eid}/{tname}: expected {expect_text!r} got {got!r}")
            self.tests.append({"kind": "prog", "name": tname, "args": args, "stdin": stdin, "fixtures": fixtures, "expect": ("text", expect_text)})
        elif expect_kind == "argv0":
            if not got.endswith(b"\n") or b"\n" in got[:-1]:
                raise SystemExit(f"argv0 output malformed {got!r}")
            self.tests.append({"kind": "prog", "name": tname, "args": args, "stdin": stdin, "fixtures": fixtures, "expect": ("argv0", None)})
        elif expect_kind in ("lines", "rev", "sorted"):
            seq = list(args)
            if expect_kind == "rev":
                seq = list(reversed(seq))
            if expect_kind == "sorted":
                seq = sorted(seq)
            want = "".join(a + "\n" for a in seq).encode()
            if got != want:
                raise SystemExit(f"{self.module}/{self.eid}/{tname}: expected {want!r} got {got!r}")
            key = {"lines": "lines", "rev": "rev", "sorted": "sorted"}[expect_kind]
            self.tests.append({"kind": "prog", "name": tname, "args": args, "stdin": stdin, "fixtures": fixtures, "expect": (key, None)})
        elif expect_kind == "system":
            tool = expect_text.decode()
            proc = run([tool] + args, tdp, stdin=stdin)
            if proc.stdout != got:
                raise SystemExit(
                    f"{self.module}/{self.eid}/{tname} != {tool}\nstudent {got!r}\ntool {proc.stdout!r}"
                )
            self.tests.append({"kind": "prog", "name": tname, "args": args, "stdin": stdin, "fixtures": fixtures, "expect": ("system", tool)})
        else:
            raise SystemExit(expect_kind)
        # The temp dir is gone; system compare above used tdp after the with-block. BUG.
        # Fixed below by restructuring. This function is replaced.


def add_func_checked(ex: Ex, tname: str, main_src: str, expect: bytes, args: list[str] | None = None, headers: dict[str, str] | None = None, support: str | None = None) -> None:
    main_path = MAINS / ex.module / ex.eid / f"{tname}.c"
    write(main_path, main_src)
    with tempfile.TemporaryDirectory(prefix="molgen-") as td:
        tdp = Path(td)
        incs = [ex.dir]
        headers = {**ex.provided, **(headers or {})}
        if headers:
            hdir = tdp / "inc"
            hdir.mkdir()
            for hn, ht in headers.items():
                write(hdir / hn, ht)
            incs.append(hdir)
        sources = [ex.dir / f for f in ex.files if f.endswith(".c")]
        objs = []
        for i, src in enumerate(sources):
            obj = tdp / f"s{i}.o"
            proc = run(CC + sum((["-I", str(p)] for p in incs), []) + ["-c", str(src), "-o", str(obj)], tdp)
            must(proc, f"compile {ex.module}/{ex.eid}/{src.name}")
            objs.append(obj)
        if support:
            sp = tdp / "support.c"
            sp.write_text(support)
            sobj = tdp / "support.o"
            proc = run(CC + sum((["-I", str(p)] for p in incs), []) + ["-I", str(ex.dir), "-c", str(sp), "-o", str(sobj)], tdp)
            must(proc, f"support {ex.module}/{ex.eid}")
            objs.append(sobj)
        main_o = tdp / "main.o"
        proc = run(CC + sum((["-I", str(p)] for p in incs), []) + ["-c", str(main_path), "-o", str(main_o)], tdp)
        must(proc, f"main {ex.module}/{ex.eid}/{tname}")
        exe = tdp / "exe"
        proc = run(CC + [str(main_o)] + [str(o) for o in objs] + ["-o", str(exe)], tdp)
        must(proc, f"link {ex.module}/{ex.eid}/{tname}")
        proc = run([str(exe)] + (args or []), tdp)
        must(proc, f"run {ex.module}/{ex.eid}/{tname}")
        if proc.stdout != expect:
            raise SystemExit(f"{ex.module}/{ex.eid}/{tname}\n expected {expect!r}\n got      {proc.stdout!r}")
    exp_path = EXP / ex.module / ex.eid / f"{tname}.txt"
    write(exp_path, expect.decode())
    ex.tests.append({"kind": "func", "name": tname, "main": main_path, "exp": exp_path, "args": args or []})


def add_prog_checked(ex: Ex, tname: str, args: list[str], stdin: bytes, fixtures: list[tuple[str, bytes]], mode: str, text: bytes | None = None, tool: str | None = None) -> None:
    with tempfile.TemporaryDirectory(prefix="molgenp-") as td:
        tdp = Path(td)
        work = tdp / "work"
        shutil.copytree(ex.dir, work)
        for name, data in fixtures:
            p = tdp / "fx" / name
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes(data)
        fx = tdp / "fx"
        fx.mkdir(exist_ok=True)
        if ex.kind == "Make":
            proc = run(["make"], work, timeout=20)
            must(proc, f"make {ex.eid}")
            exe = work / ex.artifact
        else:
            objs = []
            sources = [work / f for f in ex.files if f.endswith(".c")]
            for i, src in enumerate(sources):
                obj = tdp / f"s{i}.o"
                proc = run(CC + ["-c", str(src), "-o", str(obj)], tdp)
                must(proc, f"compile {src.name}")
                objs.append(obj)
            exe = tdp / "prog"
            proc = run(CC + [str(o) for o in objs] + ["-o", str(exe)], tdp)
            must(proc, f"link {ex.eid}")
        proc = run([str(exe)] + args, fx, stdin=stdin)
        must(proc, f"run {ex.module}/{ex.eid}/{tname}")
        got = proc.stdout
        if mode == "text":
            if got != text:
                raise SystemExit(f"{ex.module}/{ex.eid}/{tname}\n expected {text!r}\n got      {got!r}")
            ex.tests.append({"kind": "prog", "name": tname, "args": args, "stdin": stdin, "fixtures": fixtures, "expect": ("text", text)})
        elif mode == "stderr":
            # An error message: nothing on stdout, the message on stderr.
            if got != b"" or proc.stderr != text:
                raise SystemExit(f"{ex.module}/{ex.eid}/{tname}\n expected stderr {text!r}\n got stdout {got!r} stderr {proc.stderr!r}")
            ex.tests.append({"kind": "prog", "name": tname, "args": args, "stdin": stdin, "fixtures": fixtures, "expect": ("stderr", text)})
        elif mode == "argv0":
            # Re-run is unnecessary: mol sets argv0 itself. Just require a single line.
            if got.count(b"\n") != 1:
                raise SystemExit(f"argv0 {got!r}")
            ex.tests.append({"kind": "prog", "name": tname, "args": args, "stdin": stdin, "fixtures": fixtures, "expect": ("argv0", None)})
        elif mode in ("lines", "rev", "sorted"):
            seq = list(args)
            if mode == "rev":
                seq = list(reversed(seq))
            if mode == "sorted":
                seq = sorted(seq)
            want = "".join(a + "\n" for a in seq).encode()
            if got != want:
                raise SystemExit(f"{ex.module}/{ex.eid}/{tname}\n expected {want!r}\n got      {got!r}")
            ex.tests.append({"kind": "prog", "name": tname, "args": args, "stdin": stdin, "fixtures": fixtures, "expect": (mode, None)})
        elif mode == "system":
            assert tool
            sys = run([tool] + args, fx, stdin=stdin)
            if sys.stdout != got:
                raise SystemExit(f"{ex.module}/{ex.eid}/{tname} != {tool}\nstudent {got!r}\ntool {sys.stdout!r}")
            ex.tests.append({"kind": "prog", "name": tname, "args": args, "stdin": stdin, "fixtures": fixtures, "expect": ("system", tool)})
        else:
            raise SystemExit(mode)


def add_lib_func(ex: Ex, tname: str, main_src: str, expect: bytes) -> None:
    main_path = MAINS / ex.module / ex.eid / f"{tname}.c"
    write(main_path, main_src)
    with tempfile.TemporaryDirectory(prefix="mollib-") as td:
        tdp = Path(td)
        work = tdp / "work"
        shutil.copytree(ex.dir, work)
        for rel, text in ex.tree.items():
            write(work / rel, text)
        if ex.kind == "LibScript":
            proc = run(["sh", "libft_creator.sh"], work, timeout=20)
            must(proc, "libft_creator")
        else:
            proc = run(["make"], work, timeout=20)
            must(proc, "make libft")
            # .o files next to their .c files
            for rel in ex.tree:
                if rel.endswith(".c") and not (work / rel[:-2]).with_suffix(".o").is_file():
                    raise SystemExit(f"make did not leave {rel[:-2]}.o next to {rel}")
            # hygiene of the reference makefile
            proc = run(["make", "clean"], work)
            must(proc, "make clean")
            if any(p.suffix == ".o" for p in work.rglob("*")) or not (work / "libft.a").is_file():
                raise SystemExit("make clean left a bad tree")
            proc = run(["make", "fclean"], work)
            must(proc, "make fclean")
            if (work / "libft.a").exists() or any(p.suffix == ".o" for p in work.rglob("*")):
                raise SystemExit("make fclean left a bad tree")
            proc = run(["make", "re"], work)
            must(proc, "make re")
        lib = work / ex.artifact
        if not lib.is_file():
            raise SystemExit(f"missing {lib}")
        main_o = tdp / "main.o"
        proc = run(CC + ["-c", str(main_path), "-o", str(main_o)], tdp)
        must(proc, "lib main")
        exe = tdp / "exe"
        proc = run(CC + [str(main_o), str(lib), "-o", str(exe)], tdp)
        must(proc, "lib link")
        proc = run([str(exe)], tdp)
        must(proc, "lib run")
        if proc.stdout != expect:
            raise SystemExit(f"lib {ex.eid}/{tname}\n expected {expect!r}\n got {proc.stdout!r}")
    exp_path = EXP / ex.module / ex.eid / f"{tname}.txt"
    write(exp_path, expect.decode())
    ex.tests.append({"kind": "func", "name": tname, "main": main_path, "exp": exp_path, "args": []})


H = {
    "putchar": '''#include <unistd.h>
void ft_putchar(char c)
{
    write(1, &c, 1);
}
''',
    "alphabet": '''#include <unistd.h>
void ft_print_alphabet(void)
{
    char c;
    c = 'a';
    while (c <= 'z')
    {
        write(1, &c, 1);
        c++;
    }
    write(1, "\\n", 1);
}
''',
    "ralpha": '''#include <unistd.h>
void ft_print_reverse_alphabet(void)
{
    char c;
    c = 'z';
    while (c >= 'a')
    {
        write(1, &c, 1);
        c--;
    }
    write(1, "\\n", 1);
}
''',
    "numbers": '''#include <unistd.h>
void ft_print_numbers(void)
{
    char c;
    c = '0';
    while (c <= '9')
    {
        write(1, &c, 1);
        c++;
    }
    write(1, "\\n", 1);
}
''',
    "isneg": '''#include <unistd.h>
void ft_is_negative(int n)
{
    char c;
    c = n < 0 ? 'N' : 'P';
    write(1, &c, 1);
}
''',
    "putnbr": '''#include <unistd.h>
void ft_putnbr(int nb)
{
    long n;
    char d[16];
    int i;
    n = nb;
    if (n < 0)
    {
        write(1, "-", 1);
        n = -n;
    }
    i = 0;
    if (n == 0)
        d[i++] = '0';
    while (n > 0)
    {
        d[i++] = (char)('0' + (n % 10));
        n /= 10;
    }
    while (i > 0)
    {
        i--;
        write(1, &d[i], 1);
    }
}
''',
    "putstr": '''#include <unistd.h>
void ft_putstr(char *str)
{
    int i;
    i = 0;
    while (str[i])
        i++;
    write(1, str, i);
}
''',
    "strlen": '''int ft_strlen(char *str)
{
    int i;
    i = 0;
    while (str[i])
        i++;
    return (i);
}
''',
    "swap": '''void ft_swap(int *a, int *b)
{
    int t;
    t = *a;
    *a = *b;
    *b = t;
}
''',
    "strcmp": '''int ft_strcmp(char *s1, char *s2)
{
    int i;
    i = 0;
    while (s1[i] && s1[i] == s2[i])
        i++;
    return ((unsigned char)s1[i] - (unsigned char)s2[i]);
}
''',
}


def comb_text(n: int) -> str:
    parts = ["".join(str(d) for d in c) for c in itertools.combinations(range(10), n)]
    return ", ".join(parts) + "\n"


def comb2_text() -> str:
    parts = [f"{a:02d} {b:02d}" for a in range(100) for b in range(a + 1, 100)]
    return ", ".join(parts) + "\n"


COMB_C = r'''#include <unistd.h>
void ft_print_comb(void)
{
    char d[6];
    int a;
    int b;
    int c;
    int first;
    d[3] = ',';
    d[4] = ' ';
    first = 1;
    a = 0;
    while (a <= 7)
    {
        b = a + 1;
        while (b <= 8)
        {
            c = b + 1;
            while (c <= 9)
            {
                if (!first)
                    write(1, d + 3, 2);
                first = 0;
                d[0] = '0' + a;
                d[1] = '0' + b;
                d[2] = '0' + c;
                write(1, d, 3);
                c++;
            }
            b++;
        }
        a++;
    }
    write(1, "\n", 1);
}
'''

COMB2_C = r'''#include <unistd.h>
void ft_print_comb2(void)
{
    char buf[8];
    int a;
    int b;
    int first;
    first = 1;
    a = 0;
    while (a <= 98)
    {
        b = a + 1;
        while (b <= 99)
        {
            if (!first)
                write(1, ", ", 2);
            first = 0;
            buf[0] = '0' + a / 10;
            buf[1] = '0' + a % 10;
            buf[2] = ' ';
            buf[3] = '0' + b / 10;
            buf[4] = '0' + b % 10;
            write(1, buf, 5);
            b++;
        }
        a++;
    }
    write(1, "\n", 1);
}
'''

COMBN_C = r'''#include <unistd.h>
void print_one(int *d, int n, int *first)
{
    char buf[12];
    int i;
    if (!*first)
        write(1, ", ", 2);
    *first = 0;
    i = 0;
    while (i < n)
    {
        buf[i] = '0' + d[i];
        i++;
    }
    write(1, buf, n);
}
void rec(int *d, int n, int k, int start, int *first)
{
    int i;
    if (k == n)
    {
        print_one(d, n, first);
        return;
    }
    i = start;
    while (i <= 10 - (n - k))
    {
        d[k] = i;
        rec(d, n, k + 1, i + 1, first);
        i++;
    }
}
void ft_print_combn(int n)
{
    int d[10];
    int first;
    first = 1;
    if (n < 1 || n > 9)
        return;
    rec(d, n, 0, 0, &first);
    write(1, "\n", 1);
}
'''


def build_c00() -> None:
    ex = Ex("C00", "ex00", "ft_putchar", "Objects", ["write"], ["ft_putchar.c"])
    ex.add_sources({"ft_putchar.c": H["putchar"]})
    add_func_checked(ex, "chars", '''#include <unistd.h>
void ft_putchar(char c);
int main(void)
{
    ft_putchar('a');
    ft_putchar('Z');
    ft_putchar('0');
    ft_putchar('\\n');
    return (0);
}
''', b"aZ0\n")

    ex = Ex("C00", "ex01", "ft_print_alphabet", "Objects", ["write"], ["ft_print_alphabet.c"])
    ex.add_sources({"ft_print_alphabet.c": H["alphabet"]})
    add_func_checked(ex, "all", '''void ft_print_alphabet(void);
int main(void){ft_print_alphabet();return 0;}
''', b"abcdefghijklmnopqrstuvwxyz\n")

    ex = Ex("C00", "ex02", "ft_print_reverse_alphabet", "Objects", ["write"], ["ft_print_reverse_alphabet.c"])
    ex.add_sources({"ft_print_reverse_alphabet.c": H["ralpha"]})
    add_func_checked(ex, "all", '''void ft_print_reverse_alphabet(void);
int main(void){ft_print_reverse_alphabet();return 0;}
''', b"zyxwvutsrqponmlkjihgfedcba\n")

    ex = Ex("C00", "ex03", "ft_print_numbers", "Objects", ["write"], ["ft_print_numbers.c"])
    ex.add_sources({"ft_print_numbers.c": H["numbers"]})
    add_func_checked(ex, "all", '''void ft_print_numbers(void);
int main(void){ft_print_numbers();return 0;}
''', b"0123456789\n")

    ex = Ex("C00", "ex04", "ft_is_negative", "Objects", ["write"], ["ft_is_negative.c"])
    ex.add_sources({"ft_is_negative.c": H["isneg"]})
    add_func_checked(ex, "signs", '''void ft_is_negative(int n);
int main(void){
    ft_is_negative(-1);
    ft_is_negative(0);
    ft_is_negative(42);
    ft_is_negative(-2147483648);
    return 0;
}
''', b"NPPN")

    ex = Ex("C00", "ex05", "ft_print_comb", "Objects", ["write"], ["ft_print_comb.c"], timeout=4000)
    ex.add_sources({"ft_print_comb.c": COMB_C})
    add_func_checked(ex, "all", '''void ft_print_comb(void);
int main(void){ft_print_comb();return 0;}
''', comb_text(3).encode())

    ex = Ex("C00", "ex06", "ft_print_comb2", "Objects", ["write"], ["ft_print_comb2.c"], timeout=4000)
    ex.add_sources({"ft_print_comb2.c": COMB2_C})
    add_func_checked(ex, "all", '''void ft_print_comb2(void);
int main(void){ft_print_comb2();return 0;}
''', comb2_text().encode())

    ex = Ex("C00", "ex07", "ft_putnbr", "Objects", ["write"], ["ft_putnbr.c"])
    ex.add_sources({"ft_putnbr.c": H["putnbr"]})
    add_func_checked(ex, "basic", '''void ft_putnbr(int n);
int main(void){
    ft_putnbr(0); write_sep();
    return 0;
}
'''.replace("write_sep();", 'ft_putnbr(42); ft_putnbr(-42); ft_putnbr(-2147483648); ft_putnbr(2147483647); return 0;}').split("return 0;")[0] if False else '''#include <unistd.h>
void ft_putnbr(int n);
int main(void)
{
    ft_putnbr(0);
    write(1, "\\n", 1);
    ft_putnbr(42);
    write(1, "\\n", 1);
    ft_putnbr(-42);
    write(1, "\\n", 1);
    ft_putnbr(-2147483648);
    write(1, "\\n", 1);
    ft_putnbr(2147483647);
    write(1, "\\n", 1);
    return (0);
}
''', b"0\n42\n-42\n-2147483648\n2147483647\n")

    ex = Ex("C00", "ex08", "ft_print_combn", "Objects", ["write"], ["ft_print_combn.c"], timeout=4000)
    ex.add_sources({"ft_print_combn.c": COMBN_C})
    add_func_checked(ex, "n1", '''void ft_print_combn(int n);
int main(void){ft_print_combn(1);return 0;}
''', comb_text(1).encode())
    add_func_checked(ex, "n2", '''void ft_print_combn(int n);
int main(void){ft_print_combn(2);return 0;}
''', comb_text(2).encode())
    add_func_checked(ex, "n9", '''void ft_print_combn(int n);
int main(void){ft_print_combn(9);return 0;}
''', comb_text(9).encode())


def print_input_counts(exercises) -> None:
    from collections import defaultdict
    mods = defaultdict(lambda: {"mains": 0, "inputs": 0, "exercises": 0})
    for ex in exercises:
        mods[ex.module]["exercises"] += 1
        for test in ex.tests:
            mods[ex.module]["mains"] += 1
            if "inputs" in test:
                mods[ex.module]["inputs"] += test["inputs"]
            elif test["kind"] == "func":
                data = Path(test["exp"]).read_bytes()
                mods[ex.module]["inputs"] += max(1, data.count(b"\n"))
            else:
                mods[ex.module]["inputs"] += 1
    total_m = total_i = 0
    for name in sorted(mods):
        row = mods[name]
        total_m += row["mains"]
        total_i += row["inputs"]
        print(f"{name} exercises={row['exercises']} mains={row['mains']} inputs={row['inputs']}")
    print(f"TOTAL mains={total_m} inputs={total_i}")


# The rest of the builders live in build_suite_rest.py and are imported.
if __name__ == "__main__":
    from build_suite_rest import build_rest
    from build_suite_more import emit, wrongs
    for p in (REF, MAINS, EXP, WRONG):
        if p.exists():
            shutil.rmtree(p)
    EXERCISES.clear()
    build_c00()
    build_rest(Ex, add_func_checked, add_prog_checked, add_lib_func, H)
    from expand_edges import expand
    from expand_more import expand_more
    expand(EXERCISES, add_func_checked, add_prog_checked)
    expand_more(EXERCISES, add_func_checked)
    emit(EXERCISES, ROOT)
    wrongs(REF, WRONG)
    print(f"generated {len(EXERCISES)} exercises")
    print_input_counts(EXERCISES)
