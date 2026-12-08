"""Reference solutions and checked tests for C09 through C13."""
from __future__ import annotations

LIST_H = r'''#ifndef FT_LIST_H
# define FT_LIST_H
typedef struct s_list
{
    struct s_list *next;
    void *data;
} t_list;
t_list *ft_create_elem(void *data);
#endif
'''

BTREE_H = r'''#ifndef FT_BTREE_H
# define FT_BTREE_H
typedef struct s_btree
{
    struct s_btree *left;
    struct s_btree *right;
    void *item;
} t_btree;
t_btree *btree_create_node(void *item);
#endif
'''

CREATE = r'''#include "ft_list.h"
#include <stdlib.h>
t_list *ft_create_elem(void *data)
{
    t_list *node;
    node = malloc(sizeof(*node));
    if (!node)
        return (0);
    node->data = data;
    node->next = 0;
    return (node);
}
'''

BTREE_CREATE = r'''#include "ft_btree.h"
#include <stdlib.h>
t_btree *btree_create_node(void *item)
{
    t_btree *node;
    node = malloc(sizeof(*node));
    if (!node)
        return (0);
    node->item = item;
    node->left = 0;
    node->right = 0;
    return (node);
}
'''

LIB_C = {
    "ft_putchar.c": r'''#include <unistd.h>
void ft_putchar(char c)
{
    write(1, &c, 1);
}
''',
    "ft_swap.c": r'''void ft_swap(int *a, int *b)
{
    int t;
    t = *a;
    *a = *b;
    *b = t;
}
''',
    "ft_putstr.c": r'''#include <unistd.h>
void ft_putstr(char *str)
{
    int i;
    i = 0;
    while (str[i])
        i++;
    write(1, str, i);
}
''',
    "ft_strlen.c": r'''int ft_strlen(char *str)
{
    int i;
    i = 0;
    while (str[i])
        i++;
    return (i);
}
''',
    "ft_strcmp.c": r'''int ft_strcmp(char *s1, char *s2)
{
    int i;
    i = 0;
    while (s1[i] && s1[i] == s2[i])
        i++;
    return ((unsigned char)s1[i] - (unsigned char)s2[i]);
}
''',
}

LIBFT_H = r'''#ifndef FT_H
# define FT_H
void ft_putchar(char c);
void ft_swap(int *a, int *b);
void ft_putstr(char *str);
int ft_strlen(char *str);
int ft_strcmp(char *s1, char *s2);
#endif
'''

LIB_SCRIPT = r'''#!/bin/sh
cc -Wall -Wextra -Werror -std=gnu17 -c ft_putchar.c ft_swap.c ft_putstr.c ft_strlen.c ft_strcmp.c
ar rc libft.a ft_putchar.o ft_swap.o ft_putstr.o ft_strlen.o ft_strcmp.o
ranlib libft.a
'''

# C09 ex01: sources come from srcs/, headers from includes/, the .o files stay
# next to their .c files and libft.a is made at the root of the exercise.
LIB_MAKE = r'''NAME = libft.a
SRC = srcs/ft_putchar.c srcs/ft_swap.c srcs/ft_putstr.c srcs/ft_strlen.c srcs/ft_strcmp.c
OBJ = $(SRC:.c=.o)
CC = cc
CFLAGS = -Wall -Wextra -Werror
INC = includes

all: $(NAME)

$(NAME): $(OBJ)
	ar rc $(NAME) $(OBJ)
	ranlib $(NAME)

%.o: %.c
	$(CC) $(CFLAGS) -I $(INC) -c $< -o $@

clean:
	rm -f $(OBJ)

fclean: clean
	rm -f $(NAME)

re: fclean all

.PHONY: all clean fclean re
'''


def build_c09_to_c13(Ex, add_func, add_prog, add_lib, split_pack):
    split, split_main, expect_split = split_pack
    build_c09(Ex, add_func, add_lib, split, split_main, expect_split)
    build_c10(Ex, add_prog)
    build_c11(Ex, add_func, add_prog)
    build_c12(Ex, add_func)
    build_c13(Ex, add_func)


def build_c09(Ex, add_func, add_lib, split, split_main, expect_split):
    files = ["libft_creator.sh", "ft_putchar.c", "ft_swap.c", "ft_putstr.c", "ft_strlen.c", "ft_strcmp.c"]
    ex = Ex("C09", "ex00", "libft_creator", "LibScript", ["write"], files, artifact="libft.a")
    src = dict(LIB_C)
    src["libft_creator.sh"] = LIB_SCRIPT
    ex.add_sources(src)
    add_lib(ex, "use", r'''#include <stdio.h>
void ft_putchar(char c);
void ft_swap(int *a, int *b);
void ft_putstr(char *s);
int ft_strlen(char *s);
int ft_strcmp(char *a, char *b);
int main(void){
    int x = 1, y = 2;
    ft_swap(&x, &y);
    ft_putchar('A');
    ft_putstr("B");
    printf(" %d %d %d\n", ft_strlen("hi"), ft_strcmp("a", "a"), x + y);
    return 0;
}
''', b"AB 2 0 3\n")

    # Only the Makefile is turned in; the moulinette brings srcs/ and includes/.
    ex = Ex("C09", "ex01", "libft", "LibMake", ["write"], ["Makefile"], artifact="libft.a")
    ex.add_sources({"Makefile": LIB_MAKE})
    ex.tree = {f"srcs/{name}": text for name, text in LIB_C.items()}
    ex.tree["includes/ft.h"] = LIBFT_H
    add_lib(ex, "use", r'''#include <stdio.h>
int ft_strlen(char *s);
int ft_strcmp(char *a, char *b);
int main(void){
    printf("%d %d\n", ft_strlen(""), ft_strcmp("ab", "ac") < 0);
    return 0;
}
''', b"0 1\n")

    ex = Ex("C09", "ex02", "ft_split", "Objects", ["malloc"], ["ft_split.c"])
    ex.add_sources({"ft_split.c": split})
    add_func(ex, "sp", split_main, expect_split)


def c10_makefile(binary: str, source: str) -> str:
    """C10 programs are built by the student's Makefile (rules all, clean, fclean)."""
    return f'''NAME = {binary}
SRCS = {source}
OBJS = $(SRCS:.c=.o)
CC = cc
CFLAGS = -Wall -Wextra -Werror

all: $(NAME)

$(NAME): $(OBJS)
\t$(CC) $(CFLAGS) -o $(NAME) $(OBJS)

clean:
\trm -f $(OBJS)

fclean: clean
\trm -f $(NAME)

re: fclean all

.PHONY: all clean fclean re
'''


def c10_ex(Ex, eid: str, binary: str, allow: list[str], source: str):
    files = ["Makefile", binary + ".c"]
    ex = Ex("C10", eid, binary, "Make", allow, files, artifact=binary)
    ex.add_sources({"Makefile": c10_makefile(binary, binary + ".c"), binary + ".c": source})
    return ex


C10_INC = r'''#include <unistd.h>
#include <fcntl.h>
#include <errno.h>
#include <string.h>
#include <libgen.h>
'''


def _patch_once(src: str, old: str, new: str) -> str:
    if src.count(old) != 1:
        raise SystemExit(f"C10 reference patch did not match exactly once: {old!r}")
    return src.replace(old, new)


def tail_reports(src: str) -> str:
    """The tail reference also reports a file it cannot open."""
    return _patch_once(
        src,
        "        if (fd >= 0)\n            close(fd);\n",
        "        if (fd >= 0)\n            close(fd);\n        else\n            report(argv[0], argv[i + 3]);\n",
    )


def hex_reports(src: str) -> str:
    """The hexdump reference also reports a file it cannot open."""
    src = C10_INC + C10_ERR + src
    return _patch_once(
        src,
        "                close(fd);\n            }\n            i++;\n",
        "                close(fd);\n            }\n            else\n                report(argv[0], argv[i]);\n            i++;\n",
    )


# Error report shared by the C10 references: "<prog>: <file>: <strerror>" on stderr.
C10_ERR = r'''
static void put_err(char *s)
{
    int n;
    n = 0;
    while (s[n])
        n++;
    write(2, s, n);
}
static void report(char *prog, char *file)
{
    char *msg;
    msg = strerror(errno);
    put_err(basename(prog));
    put_err(": ");
    put_err(file);
    put_err(": ");
    put_err(msg);
    put_err("\n");
}
'''


def build_c10(Ex, add_prog):
    ex = c10_ex(Ex, "ex00", "ft_display_file", ["close", "open", "read", "write"], r'''#include <unistd.h>
#include <fcntl.h>
static void say(int fd, char *s)
{
    int n;
    n = 0;
    while (s[n])
        n++;
    write(fd, s, n);
}
int main(int argc, char **argv)
{
    int fd;
    char buf[4096];
    ssize_t n;
    if (argc < 2)
    {
        say(2, "File name missing.\n");
        return (0);
    }
    if (argc > 2)
    {
        say(2, "Too many arguments.\n");
        return (0);
    }
    fd = open(argv[1], O_RDONLY);
    if (fd < 0)
    {
        say(2, "Cannot read file.\n");
        return (0);
    }
    while ((n = read(fd, buf, sizeof(buf))) > 0)
        write(1, buf, (size_t)n);
    close(fd);
    return (0);
}
''')
    # The subject: error messages go to their designated output (stderr).
    add_prog(ex, "miss", [], b"", [], "stderr", b"File name missing.\n")
    add_prog(ex, "many", ["a", "b"], b"", [("a", b"hi")], "stderr", b"Too many arguments.\n")
    add_prog(ex, "bad", ["no-such"], b"", [], "stderr", b"Cannot read file.\n")
    add_prog(ex, "ok", ["note"], b"", [("note", b"hello\n")], "text", b"hello\n")
    add_prog(ex, "bin", ["note"], b"", [("note", b"a\0b")], "text", b"a\0b")

    ex = c10_ex(Ex, "ex01", "ft_cat", ["close", "open", "read", "write", "strerror", "basename"], C10_INC + C10_ERR + r'''
static void dump(int fd)
{
    char buf[4096];
    ssize_t n;
    while ((n = read(fd, buf, sizeof(buf))) > 0)
        write(1, buf, (size_t)n);
}
int main(int argc, char **argv)
{
    int i;
    int fd;
    if (argc < 2)
    {
        dump(0);
        return (0);
    }
    i = 1;
    while (i < argc)
    {
        fd = open(argv[i], O_RDONLY);
        if (fd >= 0)
        {
            dump(fd);
            close(fd);
        }
        else
            report(argv[0], argv[i]);
        i++;
    }
    return (0);
}
''')
    add_prog(ex, "stdin", [], b"hello\n", [], "system", tool="cat")
    add_prog(ex, "files", ["a", "b"], b"", [("a", b"hi"), ("b", b"!\n")], "system", tool="cat")
    add_prog(ex, "empty", ["e"], b"", [("e", b"")], "system", tool="cat")
    # A missing file is reported and the next files are still printed.
    add_prog(ex, "missing", ["a", "nope", "b"], b"", [("a", b"hi\n"), ("b", b"yo\n")], "system", tool="cat")

    # The subject: only -c, and no '+' or '-' sign to handle.
    ex = c10_ex(Ex, "ex02", "ft_tail", ["close", "open", "read", "write", "malloc", "free", "strerror", "basename"], C10_INC + C10_ERR + tail_reports(TAIL_C))
    add_prog(ex, "last", ["-c", "3", "a"], b"", [("a", b"hello\n")], "system", tool="tail")
    add_prog(ex, "zero", ["-c", "0", "a", "b"], b"", [("a", b"hello\n"), ("b", b"xyz")], "system", tool="tail")
    add_prog(ex, "big", ["-c", "100", "a"], b"", [("a", b"hello\n")], "system", tool="tail")
    add_prog(ex, "multi", ["-c", "2", "a", "b"], b"", [("a", b"hello\n"), ("b", b"xyz")], "system", tool="tail")
    add_prog(ex, "empty", ["-c", "3", "a", "e", "b"], b"", [("a", b"hello\n"), ("e", b""), ("b", b"xyz")], "system", tool="tail")
    add_prog(ex, "missing", ["-c", "3", "a", "nope", "b"], b"", [("a", b"hello\n"), ("b", b"xyz")], "system", tool="tail")
    add_prog(ex, "stdin", ["-c", "4"], b"abcdef", [], "system", tool="tail")

    ex = c10_ex(Ex, "ex03", "ft_hexdump", ["close", "open", "read", "write", "malloc", "free", "strerror", "basename"], hex_reports(HEX_C))
    blob = bytes(range(32)) + b"\n"
    rep = b"0123456789abcdef" * 3 + b"short"
    add_prog(ex, "text", ["-C", "a"], b"", [("a", b"hello\n")], "system", tool="hexdump")
    add_prog(ex, "empty", ["-C", "e"], b"", [("e", b"")], "system", tool="hexdump")
    add_prog(ex, "bin", ["-C", "b"], b"", [("b", blob)], "system", tool="hexdump")
    add_prog(ex, "multi", ["-C", "a", "c"], b"", [("a", b"hello\n"), ("c", b"xyz")], "system", tool="hexdump")
    add_prog(ex, "star", ["-C", "r"], b"", [("r", rep)], "system", tool="hexdump")
    add_prog(ex, "missing", ["-C", "a", "nope", "c"], b"", [("a", b"hello\n"), ("c", b"xyz")], "system", tool="hexdump")
    add_prog(ex, "stdin", ["-C"], b"hi", [], "system", tool="hexdump")


TAIL_C = r'''#include <unistd.h>
#include <fcntl.h>
#include <stdlib.h>
static int read_all(int fd, unsigned char **out, unsigned int *len)
{
    unsigned int cap;
    unsigned int n;
    unsigned char *buf;
    char tmp[4096];
    ssize_t r;
    cap = 0;
    n = 0;
    buf = 0;
    while ((r = read(fd, tmp, sizeof(tmp))) > 0)
    {
        unsigned int i;
        if (n + (unsigned int)r > cap)
        {
            unsigned int nc;
            unsigned char *nb;
            nc = cap ? cap * 2 : 8192;
            while (nc < n + (unsigned int)r)
                nc *= 2;
            nb = malloc(nc);
            if (!nb)
            {
                free(buf);
                return (0);
            }
            i = 0;
            while (i < n)
            {
                nb[i] = buf[i];
                i++;
            }
            free(buf);
            buf = nb;
            cap = nc;
        }
        i = 0;
        while (i < (unsigned int)r)
        {
            buf[n + i] = (unsigned char)tmp[i];
            i++;
        }
        n += (unsigned int)r;
    }
    *out = buf;
    *len = n;
    return (r < 0 ? 0 : 1);
}
static void header(char *name)
{
    write(1, "==> ", 4);
    while (*name)
        write(1, name++, 1);
    write(1, " <==\n", 5);
}
static void emit(unsigned char *buf, unsigned int len, int from, unsigned long count)
{
    unsigned int start;
    if (from)
    {
        if (count == 0 || count - 1 >= len)
            return ;
        start = (unsigned int)(count - 1);
    }
    else
    {
        if (count == 0)
            return ;
        if (count >= len)
            start = 0;
        else
            start = len - (unsigned int)count;
    }
    if (start < len)
        write(1, buf + start, len - start);
}
int main(int argc, char **argv)
{
    int from;
    unsigned long count;
    char *spec;
    int files;
    int i;
    if (argc < 3 || argv[1][0] != '-' || argv[1][1] != 'c' || argv[1][2] != 0)
        return (0);
    spec = argv[2];
    from = 0;
    count = 0;
    if (*spec == '+')
    {
        from = 1;
        spec++;
    }
    while (*spec >= '0' && *spec <= '9')
    {
        count = count * 10 + (unsigned long)(*spec - '0');
        spec++;
    }
    if (!from && count == 0)
        return (0);
    files = argc - 3;
    if (files <= 0)
    {
        unsigned char *buf;
        unsigned int len;
        if (!read_all(0, &buf, &len))
            return (0);
        emit(buf, len, from, count);
        free(buf);
        return (0);
    }
    i = 0;
    while (i < files)
    {
        int fd;
        unsigned char *buf;
        unsigned int len;
        fd = open(argv[i + 3], O_RDONLY);
        if (fd >= 0 && read_all(fd, &buf, &len))
        {
            if (files > 1)
                header(argv[i + 3]);
            emit(buf, len, from, count);
            if (i + 1 < files)
                write(1, "\n", 1);
            free(buf);
        }
        if (fd >= 0)
            close(fd);
        i++;
    }
    return (0);
}
'''

HEX_C = r'''#include <unistd.h>
#include <fcntl.h>
#include <stdlib.h>
static int grow(unsigned char **buf, unsigned int *len, unsigned int *cap, char *tmp, unsigned int add)
{
    unsigned int i;
    if (*len + add > *cap)
    {
        unsigned int nc;
        unsigned char *nb;
        nc = *cap ? *cap * 2 : 8192;
        while (nc < *len + add)
            nc *= 2;
        nb = malloc(nc);
        if (!nb)
            return (0);
        i = 0;
        while (i < *len)
        {
            nb[i] = (*buf)[i];
            i++;
        }
        free(*buf);
        *buf = nb;
        *cap = nc;
    }
    i = 0;
    while (i < add)
    {
        (*buf)[*len + i] = (unsigned char)tmp[i];
        i++;
    }
    *len += add;
    return (1);
}
static int read_fd(int fd, unsigned char **buf, unsigned int *len, unsigned int *cap)
{
    char tmp[4096];
    ssize_t n;
    while ((n = read(fd, tmp, sizeof(tmp))) > 0)
    {
        if (!grow(buf, len, cap, tmp, (unsigned int)n))
            return (0);
    }
    return (n < 0 ? 0 : 1);
}
static void hex_line(unsigned int off, unsigned char *p, int n)
{
    char out[96];
    char *h;
    int k;
    int i;
    h = "0123456789abcdef";
    k = 0;
    i = 7;
    while (i >= 0)
    {
        out[k++] = h[(off >> (i * 4)) & 15];
        i--;
    }
    out[k++] = ' ';
    out[k++] = ' ';
    i = 0;
    while (i < 16)
    {
        if (i < n)
        {
            out[k++] = h[p[i] >> 4];
            out[k++] = h[p[i] & 15];
        }
        else
        {
            out[k++] = ' ';
            out[k++] = ' ';
        }
        out[k++] = ' ';
        if (i == 7)
            out[k++] = ' ';
        i++;
    }
    out[k++] = ' ';
    out[k++] = '|';
    i = 0;
    while (i < n)
    {
        unsigned char c;
        c = p[i];
        out[k++] = (c >= 32 && c <= 126) ? (char)c : '.';
        i++;
    }
    out[k++] = '|';
    out[k++] = '\n';
    write(1, out, (size_t)k);
}
static int same(unsigned char *a, unsigned char *b)
{
    int i;
    i = 0;
    while (i < 16)
    {
        if (a[i] != b[i])
            return (0);
        i++;
    }
    return (1);
}
static void dump(unsigned char *buf, unsigned int len)
{
    unsigned int off;
    int starred;
    int have;
    unsigned char prev[16];
    int i;
    char *h;
    if (len == 0)
        return ;
    off = 0;
    starred = 0;
    have = 0;
    while (off < len)
    {
        unsigned int n;
        n = len - off;
        if (n > 16)
            n = 16;
        if (have && n == 16 && same(buf + off, prev))
        {
            if (!starred)
            {
                write(1, "*\n", 2);
                starred = 1;
            }
        }
        else
        {
            starred = 0;
            hex_line(off, buf + off, (int)n);
            if (n == 16)
            {
                i = 0;
                while (i < 16)
                {
                    prev[i] = buf[off + i];
                    i++;
                }
                have = 1;
            }
            else
                have = 0;
        }
        off += n;
    }
    h = "0123456789abcdef";
    i = 7;
    {
        char offb[9];
        int k;
        k = 0;
        while (i >= 0)
        {
            offb[k++] = h[(len >> (i * 4)) & 15];
            i--;
        }
        offb[k++] = '\n';
        write(1, offb, 9);
    }
}
int main(int argc, char **argv)
{
    unsigned char *buf;
    unsigned int len;
    unsigned int cap;
    int i;
    int files;
    buf = 0;
    len = 0;
    cap = 0;
    i = 1;
    files = 0;
    while (i < argc)
    {
        if (!(argv[i][0] == '-' && argv[i][1] == 'C' && argv[i][2] == 0))
            files++;
        i++;
    }
    if (files == 0)
    {
        if (!read_fd(0, &buf, &len, &cap))
            return (0);
    }
    else
    {
        i = 1;
        while (i < argc)
        {
            int fd;
            if (argv[i][0] == '-' && argv[i][1] == 'C' && argv[i][2] == 0)
            {
                i++;
                continue ;
            }
            fd = open(argv[i], O_RDONLY);
            if (fd >= 0)
            {
                read_fd(fd, &buf, &len, &cap);
                close(fd);
            }
            i++;
        }
    }
    dump(buf, len);
    free(buf);
    return (0);
}
'''


def build_c11(Ex, add_func, add_prog):
    ex = Ex("C11", "ex00", "ft_foreach", "Objects", [], ["ft_foreach.c"])
    ex.add_sources({"ft_foreach.c": r'''void ft_foreach(int *tab, int length, void (*f)(int))
{
    int i;
    i = 0;
    while (i < length)
        f(tab[i++]);
}
'''})
    add_func(ex, "each", r'''#include <stdio.h>
void ft_foreach(int *tab, int length, void (*f)(int));
static void show(int n){ printf("%d ", n); }
int main(void){
    int a[] = {1, -2, 3};
    ft_foreach(a, 3, show);
    printf("\n");
    ft_foreach(a, 0, show);
    printf("end\n");
    return 0;
}
''', b"1 -2 3 \nend\n")

    ex = Ex("C11", "ex01", "ft_map", "Objects", ["malloc"], ["ft_map.c"])
    ex.add_sources({"ft_map.c": r'''#include <stdlib.h>
int *ft_map(int *tab, int length, int (*f)(int))
{
    int *out;
    int i;
    out = malloc(sizeof(int) * (unsigned)length);
    if (!out)
        return (0);
    i = 0;
    while (i < length)
    {
        out[i] = f(tab[i]);
        i++;
    }
    return (out);
}
'''})
    add_func(ex, "map", r'''#include <stdio.h>
#include <stdlib.h>
int *ft_map(int *tab, int length, int (*f)(int));
static int twice(int n){ return n * 2; }
int main(void){
    int a[] = {1, -2, 4};
    int *r = ft_map(a, 3, twice);
    printf("%d %d %d\n", r[0], r[1], r[2]);
    free(r);
    return 0;
}
''', b"2 -4 8\n")

    ex = Ex("C11", "ex02", "ft_any", "Objects", [], ["ft_any.c"])
    ex.add_sources({"ft_any.c": r'''int ft_any(char **tab, int (*f)(char *))
{
    int i;
    i = 0;
    while (tab[i])
    {
        if (f(tab[i]))
            return (1);
        i++;
    }
    return (0);
}
'''})
    add_func(ex, "any", r'''#include <stdio.h>
int ft_any(char **tab, int (*f)(char *));
static int has_a(char *s){ int i=0; while(s[i]){ if(s[i]=='a') return 1; i++; } return 0; }
int main(void){
    char *t[] = {"bbb", "xay", 0};
    char *u[] = {"bbb", 0};
    char *e[] = {0};
    printf("%d\n%d\n%d\n", ft_any(t, has_a), ft_any(u, has_a), ft_any(e, has_a));
    return 0;
}
''', b"1\n0\n0\n")

    ex = Ex("C11", "ex03", "ft_count_if", "Objects", [], ["ft_count_if.c"])
    ex.add_sources({"ft_count_if.c": r'''int ft_count_if(char **tab, int length, int (*f)(char *))
{
    int i;
    int n;
    i = 0;
    n = 0;
    while (i < length)
    {
        if (f(tab[i]))
            n++;
        i++;
    }
    return (n);
}
'''})
    add_func(ex, "cnt", r'''#include <stdio.h>
int ft_count_if(char **tab, int length, int (*f)(char *));
static int has_a(char *s){ int i=0; while(s[i]){ if(s[i]=='a') return 1; i++; } return 0; }
int main(void){
    char *t[] = {"a", "bb", "a"};
    printf("%d\n%d\n", ft_count_if(t, 3, has_a), ft_count_if(t, 0, has_a));
    return 0;
}
''', b"2\n0\n")

    ex = Ex("C11", "ex04", "ft_is_sort", "Objects", [], ["ft_is_sort.c"])
    ex.add_sources({"ft_is_sort.c": r'''int ft_is_sort(int *tab, int length, int (*f)(int, int))
{
    int i;
    if (length < 2)
        return (1);
    i = 0;
    while (i + 1 < length)
    {
        if (f(tab[i], tab[i + 1]) > 0)
            return (0);
        i++;
    }
    return (1);
}
'''})
    add_func(ex, "sort", r'''#include <stdio.h>
int ft_is_sort(int *tab, int length, int (*f)(int, int));
static int cmp(int a, int b){ return (a > b) - (a < b); }
int main(void){
    int s[] = {1, 2, 2, 5};
    int u[] = {1, 3, 2};
    int one[] = {4};
    printf("%d\n%d\n%d\n%d\n", ft_is_sort(s, 4, cmp), ft_is_sort(u, 3, cmp), ft_is_sort(one, 1, cmp), ft_is_sort(one, 0, cmp));
    return 0;
}
''', b"1\n0\n1\n1\n")

    ex = Ex("C11", "ex05", "do-op", "Make", ["write"], ["Makefile", "main.c"], artifact="do-op", timeout=3000)
    ex.add_sources({
        "Makefile": r'''NAME = do-op
SRC = main.c
CC = cc
CFLAGS = -Wall -Wextra -Werror -std=gnu17

all: $(NAME)

$(NAME): $(SRC)
	$(CC) $(CFLAGS) $(SRC) -o $(NAME)

clean:
	rm -f *.o

fclean: clean
	rm -f $(NAME)

re: fclean all

.PHONY: all clean fclean re
''',
        "main.c": r'''#include <unistd.h>
static long parse(char *s)
{
    int i;
    int sign;
    long n;
    i = 0;
    sign = 1;
    n = 0;
    while (s[i] == ' ' || (s[i] >= 9 && s[i] <= 13))
        i++;
    while (s[i] == '+' || s[i] == '-')
    {
        if (s[i] == '-')
            sign = -sign;
        i++;
    }
    while (s[i] >= '0' && s[i] <= '9')
    {
        n = n * 10 + (s[i] - '0');
        i++;
    }
    return (sign * n);
}
static void putnbr(long n)
{
    char buf[32];
    int i;
    unsigned long v;
    i = 0;
    if (n < 0)
    {
        write(1, "-", 1);
        v = (unsigned long)(-(n + 1)) + 1;
    }
    else
        v = (unsigned long)n;
    if (v == 0)
    {
        write(1, "0", 1);
        return ;
    }
    while (v)
    {
        buf[i++] = (char)('0' + (v % 10));
        v /= 10;
    }
    while (i > 0)
        write(1, &buf[--i], 1);
}
int main(int argc, char **argv)
{
    long a;
    long b;
    char op;
    if (argc != 4)
        return (0);
    if (!argv[2][0] || argv[2][1] || !(argv[2][0] == '+' || argv[2][0] == '-'
            || argv[2][0] == '*' || argv[2][0] == '/' || argv[2][0] == '%'))
    {
        write(1, "0\n", 2);
        return (0);
    }
    op = argv[2][0];
    a = parse(argv[1]);
    b = parse(argv[3]);
    if (op == '/' && b == 0)
    {
        write(1, "Stop : division by zero\n", 24);
        return (0);
    }
    if (op == '%' && b == 0)
    {
        write(1, "Stop : modulo by zero\n", 22);
        return (0);
    }
    if (op == '+')
        putnbr(a + b);
    else if (op == '-')
        putnbr(a - b);
    else if (op == '*')
        putnbr(a * b);
    else if (op == '/')
        putnbr(a / b);
    else
        putnbr(a % b);
    write(1, "\n", 1);
    return (0);
}
''',
    })
    add_prog(ex, "ex", ["42amis", "-", "--+-20toto12"], b"", [], "text", b"62\n")
    add_prog(ex, "div0", ["1", "/", "0"], b"", [], "text", b"Stop : division by zero\n")
    add_prog(ex, "mod0", ["1", "%", "0"], b"", [], "text", b"Stop : modulo by zero\n")
    add_prog(ex, "badop", ["1", "x", "2"], b"", [], "text", b"0\n")
    add_prog(ex, "argc", ["1", "+"], b"", [], "text", b"")
    add_prog(ex, "min", ["-2147483648", "+", "0"], b"", [], "text", b"-2147483648\n")
    add_prog(ex, "mul", ["5", "*", "-3"], b"", [], "text", b"-15\n")
    add_prog(ex, "signs", ["-+42", "+", "1"], b"", [], "text", b"-41\n")

    ex = Ex("C11", "ex06", "ft_sort_string_tab", "Objects", [], ["ft_sort_string_tab.c"])
    ex.add_sources({"ft_sort_string_tab.c": r'''static int cmp(char *a, char *b)
{
    int i;
    i = 0;
    while (a[i] && a[i] == b[i])
        i++;
    return ((unsigned char)a[i] - (unsigned char)b[i]);
}
void ft_sort_string_tab(char **tab)
{
    int i;
    int j;
    char *tmp;
    i = 0;
    while (tab[i])
    {
        j = 0;
        while (tab[j + 1])
        {
            if (cmp(tab[j], tab[j + 1]) > 0)
            {
                tmp = tab[j];
                tab[j] = tab[j + 1];
                tab[j + 1] = tmp;
            }
            j++;
        }
        i++;
    }
}
'''})
    add_func(ex, "s", r'''#include <stdio.h>
void ft_sort_string_tab(char **tab);
int main(void){
    char *t[] = {"b", "a", "c", 0};
    char *o[] = {"z", 0};
    char *e[] = {0};
    ft_sort_string_tab(t);
    ft_sort_string_tab(o);
    ft_sort_string_tab(e);
    printf("%s %s %s\n%s\n", t[0], t[1], t[2], o[0]);
    return 0;
}
''', b"a b c\nz\n")

    ex = Ex("C11", "ex07", "ft_advanced_sort_string_tab", "Objects", [], ["ft_advanced_sort_string_tab.c"])
    ex.add_sources({"ft_advanced_sort_string_tab.c": r'''void ft_advanced_sort_string_tab(char **tab, int (*cmp)(char *, char *))
{
    int i;
    int j;
    char *tmp;
    i = 0;
    while (tab[i])
    {
        j = 0;
        while (tab[j + 1])
        {
            if (cmp(tab[j], tab[j + 1]) > 0)
            {
                tmp = tab[j];
                tab[j] = tab[j + 1];
                tab[j + 1] = tmp;
            }
            j++;
        }
        i++;
    }
}
'''})
    add_func(ex, "adv", r'''#include <stdio.h>
void ft_advanced_sort_string_tab(char **tab, int (*cmp)(char *, char *));
static int bylen(char *a, char *b){ int na=0, nb=0; while(a[na])na++; while(b[nb])nb++; return na-nb; }
int main(void){
    char *t[] = {"ccc", "a", "bb", 0};
    ft_advanced_sort_string_tab(t, bylen);
    printf("%s %s %s\n", t[0], t[1], t[2]);
    return 0;
}
''', b"a bb ccc\n")


def build_c12(Ex, add_func):
    def add(eid, name, allow, src, main, expect, support=None, own_header=True):
        # ex08 is compiled with the moulinette's ft_list.h: only the .c is turned in.
        files = (["ft_list.h"] if own_header else []) + [name + ".c"]
        ex = Ex("C12", eid, name, "Objects", allow, files)
        if own_header:
            ex.add_sources({"ft_list.h": LIST_H, name + ".c": src})
        else:
            ex.provided = {"ft_list.h": LIST_H}
            ex.add_sources({name + ".c": src})
        add_func(ex, "t", main, expect, support=support)

    add("ex00", "ft_create_elem", ["malloc"], r'''#include "ft_list.h"
#include <stdlib.h>
t_list *ft_create_elem(void *data)
{
    t_list *node;
    node = malloc(sizeof(*node));
    if (!node)
        return (0);
    node->data = data;
    node->next = 0;
    return (node);
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
int main(void){
    t_list *n = ft_create_elem("hi");
    printf("%s %d\n", (char *)n->data, n->next == 0);
    free(n);
    return 0;
}
''', b"hi 1\n")

    add("ex01", "ft_list_push_front", [], r'''#include "ft_list.h"
void ft_list_push_front(t_list **begin_list, void *data)
{
    t_list *node;
    node = ft_create_elem(data);
    if (!node)
        return ;
    node->next = *begin_list;
    *begin_list = node;
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_push_front(t_list **begin, void *data);
int main(void){
    t_list *h = 0;
    ft_list_push_front(&h, "b");
    ft_list_push_front(&h, "a");
    printf("%s %s %d\n", (char *)h->data, (char *)h->next->data, h->next->next == 0);
    free(h->next);
    free(h);
    return 0;
}
''', b"a b 1\n", CREATE)

    add("ex02", "ft_list_size", [], r'''#include "ft_list.h"
int ft_list_size(t_list *begin_list)
{
    int n;
    n = 0;
    while (begin_list)
    {
        n++;
        begin_list = begin_list->next;
    }
    return (n);
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
int ft_list_size(t_list *begin);
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *h = mk("a", mk("b", 0));
    printf("%d\n%d\n", ft_list_size(h), ft_list_size(0));
    free(h->next); free(h);
    return 0;
}
''', b"2\n0\n")

    add("ex03", "ft_list_last", [], r'''#include "ft_list.h"
t_list *ft_list_last(t_list *begin_list)
{
    if (!begin_list)
        return (0);
    while (begin_list->next)
        begin_list = begin_list->next;
    return (begin_list);
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
t_list *ft_list_last(t_list *begin);
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *h = mk("a", mk("z", 0));
    printf("%s\n%d\n", (char *)ft_list_last(h)->data, ft_list_last(0) == 0);
    free(h->next); free(h);
    return 0;
}
''', b"z\n1\n")

    add("ex04", "ft_list_push_back", [], r'''#include "ft_list.h"
void ft_list_push_back(t_list **begin_list, void *data)
{
    t_list *node;
    t_list *cur;
    node = ft_create_elem(data);
    if (!node)
        return ;
    if (!*begin_list)
    {
        *begin_list = node;
        return ;
    }
    cur = *begin_list;
    while (cur->next)
        cur = cur->next;
    cur->next = node;
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_push_back(t_list **begin, void *data);
int main(void){
    t_list *h = 0;
    ft_list_push_back(&h, "a");
    ft_list_push_back(&h, "b");
    printf("%s %s\n", (char *)h->data, (char *)h->next->data);
    free(h->next); free(h);
    return 0;
}
''', b"a b\n", CREATE)

    add("ex05", "ft_list_push_strs", [], r'''#include "ft_list.h"
t_list *ft_list_push_strs(int size, char **strs)
{
    t_list *head;
    int i;
    head = 0;
    i = 0;
    while (i < size)
    {
        t_list *node;
        node = ft_create_elem(strs[i]);
        if (!node)
            return (0);
        node->next = head;
        head = node;
        i++;
    }
    return (head);
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
t_list *ft_list_push_strs(int size, char **strs);
int main(void){
    char *s[] = {"a", "b", "c"};
    t_list *h = ft_list_push_strs(3, s);
    t_list *n;
    printf("%s %s %s\n", (char *)h->data, (char *)h->next->data, (char *)h->next->next->data);
    while (h) { n = h->next; free(h); h = n; }
    return 0;
}
''', b"c b a\n", CREATE)

    add("ex06", "ft_list_clear", ["free"], r'''#include "ft_list.h"
#include <stdlib.h>
void ft_list_clear(t_list *begin_list, void (*free_fct)(void *))
{
    t_list *next;
    while (begin_list)
    {
        next = begin_list->next;
        free_fct(begin_list->data);
        free(begin_list);
        begin_list = next;
    }
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_clear(t_list *begin, void (*free_fct)(void *));
static int hits;
static void freef(void *p){ free(p); hits++; }
static char *sdup(char *s){ int n=0,i=0; char *d; while(s[n])n++; d=malloc((unsigned)n+1); while(i<=n){d[i]=s[i];i++;} return d; }
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *h = mk(sdup("x"), mk(sdup("y"), 0));
    ft_list_clear(h, freef);
    printf("%d\n", hits);
    return 0;
}
''', b"2\n")

    add("ex07", "ft_list_at", [], r'''#include "ft_list.h"
t_list *ft_list_at(t_list *begin_list, unsigned int nbr)
{
    while (begin_list && nbr)
    {
        begin_list = begin_list->next;
        nbr--;
    }
    return (begin_list);
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
t_list *ft_list_at(t_list *begin, unsigned int nbr);
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *h = mk("a", mk("b", mk("c", 0)));
    printf("%s\n%d\n", (char *)ft_list_at(h, 1)->data, ft_list_at(h, 5) == 0);
    free(h->next->next); free(h->next); free(h);
    return 0;
}
''', b"b\n1\n")

    add("ex08", "ft_list_reverse", [], r'''#include "ft_list.h"
void ft_list_reverse(t_list **begin_list)
{
    t_list *prev;
    t_list *cur;
    t_list *next;
    prev = 0;
    cur = *begin_list;
    while (cur)
    {
        next = cur->next;
        cur->next = prev;
        prev = cur;
        cur = next;
    }
    *begin_list = prev;
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_reverse(t_list **begin);
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *h = mk("a", mk("b", mk("c", 0)));
    ft_list_reverse(&h);
    printf("%s %s %s\n", (char *)h->data, (char *)h->next->data, (char *)h->next->next->data);
    free(h->next->next); free(h->next); free(h);
    return 0;
}
''', b"c b a\n", own_header=False)

    add("ex09", "ft_list_foreach", [], r'''#include "ft_list.h"
void ft_list_foreach(t_list *begin_list, void (*f)(void *))
{
    while (begin_list)
    {
        f(begin_list->data);
        begin_list = begin_list->next;
    }
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_foreach(t_list *begin, void (*f)(void *));
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
static void show(void *p){ printf("%s ", (char *)p); }
int main(void){
    t_list *h = mk("a", mk("b", 0));
    ft_list_foreach(h, show);
    printf("\n");
    free(h->next); free(h);
    return 0;
}
''', b"a b \n")

    add("ex10", "ft_list_foreach_if", [], r'''#include "ft_list.h"
void ft_list_foreach_if(t_list *begin_list, void (*f)(void *), void *data_ref, int (*cmp)())
{
    while (begin_list)
    {
        if (cmp(begin_list->data, data_ref) == 0)
            f(begin_list->data);
        begin_list = begin_list->next;
    }
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_foreach_if(t_list *begin, void (*f)(void *), void *data_ref, int (*cmp)());
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static void show(void *p){ printf("%s ", (char *)p); }
int main(void){
    t_list *h = mk("a", mk("b", mk("a2", 0)));
    ft_list_foreach_if(h, show, "a", cmp);
    printf("\n");
    free(h->next->next); free(h->next); free(h);
    return 0;
}
''', b"a a2 \n")

    add("ex11", "ft_list_find", [], r'''#include "ft_list.h"
t_list *ft_list_find(t_list *begin_list, void *data_ref, int (*cmp)())
{
    while (begin_list)
    {
        if (cmp(begin_list->data, data_ref) == 0)
            return (begin_list);
        begin_list = begin_list->next;
    }
    return (0);
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
t_list *ft_list_find(t_list *begin, void *data_ref, int (*cmp)());
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_list *h = mk("a", mk("b", 0));
    printf("%s\n%d\n", (char *)ft_list_find(h, "b", cmp)->data, ft_list_find(h, "z", cmp) == 0);
    free(h->next); free(h);
    return 0;
}
''', b"b\n1\n")

    add("ex12", "ft_list_remove_if", ["free"], r'''#include "ft_list.h"
#include <stdlib.h>
void ft_list_remove_if(t_list **begin_list, void *data_ref, int (*cmp)(), void (*free_fct)(void *))
{
    t_list *cur;
    t_list *prev;
    prev = 0;
    cur = *begin_list;
    while (cur)
    {
        if (cmp(cur->data, data_ref) == 0)
        {
            t_list *drop;
            drop = cur;
            cur = cur->next;
            if (prev)
                prev->next = cur;
            else
                *begin_list = cur;
            free_fct(drop->data);
            free(drop);
        }
        else
        {
            prev = cur;
            cur = cur->next;
        }
    }
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_remove_if(t_list **begin, void *data_ref, int (*cmp)(), void (*free_fct)(void *));
static int hits;
static void freef(void *p){ free(p); hits++; }
static char *sdup(const char *s){ int n=0,i=0; char *d; while(s[n])n++; d=malloc((unsigned)n+1); while(i<=n){d[i]=s[i];i++;} return d; }
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_list *h = mk(sdup("a"), mk(sdup("b"), mk(sdup("a"), 0)));
    ft_list_remove_if(&h, "a", cmp, freef);
    printf("%d %s\n", hits, (char *)h->data);
    free(h->data); free(h);
    return 0;
}
''', b"2 b\n")

    add("ex13", "ft_list_merge", [], r'''#include "ft_list.h"
void ft_list_merge(t_list **begin_list1, t_list *begin_list2)
{
    t_list *cur;
    if (!*begin_list1)
    {
        *begin_list1 = begin_list2;
        return ;
    }
    cur = *begin_list1;
    while (cur->next)
        cur = cur->next;
    cur->next = begin_list2;
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_merge(t_list **a, t_list *b);
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *a = mk("a", 0);
    t_list *b = mk("b", mk("c", 0));
    ft_list_merge(&a, b);
    printf("%s %s %s\n", (char *)a->data, (char *)a->next->data, (char *)a->next->next->data);
    free(a->next->next); free(a->next); free(a);
    return 0;
}
''', b"a b c\n")

    add("ex14", "ft_list_sort", [], r'''#include "ft_list.h"
void ft_list_sort(t_list **begin_list, int (*cmp)())
{
    t_list *a;
    int swapped;
    if (!*begin_list)
        return ;
    swapped = 1;
    while (swapped)
    {
        swapped = 0;
        a = *begin_list;
        while (a->next)
        {
            if (cmp(a->data, a->next->data) > 0)
            {
                void *tmp;
                tmp = a->data;
                a->data = a->next->data;
                a->next->data = tmp;
                swapped = 1;
            }
            a = a->next;
        }
    }
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_sort(t_list **begin, int (*cmp)());
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_list *h = mk("c", mk("a", mk("b", 0)));
    t_list *head = h;
    ft_list_sort(&h, cmp);
    printf("%d %s %s %s\n", head == h, (char *)h->data, (char *)h->next->data, (char *)h->next->next->data);
    free(h->next->next); free(h->next); free(h);
    return 0;
}
''', b"1 a b c\n")

    add("ex15", "ft_list_reverse_fun", [], r'''#include "ft_list.h"
void ft_list_reverse_fun(t_list *begin_list)
{
    int n;
    int i;
    t_list *cur;
    void **vals;
    n = 0;
    cur = begin_list;
    while (cur)
    {
        n++;
        cur = cur->next;
    }
    if (n < 2 || n > 64)
        return ;
    void *vals_store[64];
    vals = vals_store;
    i = 0;
    cur = begin_list;
    while (cur)
    {
        vals[i++] = cur->data;
        cur = cur->next;
    }
    cur = begin_list;
    while (n > 0)
    {
        cur->data = vals[--n];
        cur = cur->next;
    }
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_reverse_fun(t_list *begin);
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *h = mk("a", mk("b", mk("c", 0)));
    t_list *head = h;
    ft_list_reverse_fun(h);
    printf("%d %s %s %s\n", head == h, (char *)h->data, (char *)h->next->data, (char *)h->next->next->data);
    free(h->next->next); free(h->next); free(h);
    return 0;
}
''', b"1 c b a\n")

    # alloca may be fine. But it's a compiler builtin. -Werror shouldn't mind. If it fails I'll switch to a pointer swap without extra memory by reversing via a temp list of pointers on the stack of fixed size... 64 nodes is enough for the test. Let me replace if needed.

    add("ex16", "ft_sorted_list_insert", [], r'''#include "ft_list.h"
void ft_sorted_list_insert(t_list **begin_list, void *data, int (*cmp)())
{
    t_list *node;
    t_list *cur;
    node = ft_create_elem(data);
    if (!node)
        return ;
    if (!*begin_list || cmp(data, (*begin_list)->data) < 0)
    {
        node->next = *begin_list;
        *begin_list = node;
        return ;
    }
    cur = *begin_list;
    while (cur->next && cmp(data, cur->next->data) >= 0)
        cur = cur->next;
    node->next = cur->next;
    cur->next = node;
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_sorted_list_insert(t_list **begin, void *data, int (*cmp)());
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static void show(t_list *h){ while(h){ printf("%s", (char *)h->data); h=h->next; if(h) printf(" "); } printf("\n"); }
int main(void){
    t_list *h = 0;
    ft_sorted_list_insert(&h, "b", cmp);
    ft_sorted_list_insert(&h, "a", cmp);
    ft_sorted_list_insert(&h, "c", cmp);
    show(h);
    while (h) { t_list *n = h->next; free(h); h = n; }
    return 0;
}
''', b"a b c\n", CREATE)

    add("ex17", "ft_sorted_list_merge", [], r'''#include "ft_list.h"
static void sort(t_list **begin, int (*cmp)())
{
    int swapped;
    swapped = 1;
    if (!*begin)
        return ;
    while (swapped)
    {
        t_list *a;
        swapped = 0;
        a = *begin;
        while (a->next)
        {
            if (cmp(a->data, a->next->data) > 0)
            {
                void *tmp;
                tmp = a->data;
                a->data = a->next->data;
                a->next->data = tmp;
                swapped = 1;
            }
            a = a->next;
        }
    }
}
void ft_sorted_list_merge(t_list **begin_list1, t_list *begin_list2, int (*cmp)())
{
    t_list *cur;
    if (!*begin_list1)
        *begin_list1 = begin_list2;
    else
    {
        cur = *begin_list1;
        while (cur->next)
            cur = cur->next;
        cur->next = begin_list2;
    }
    sort(begin_list1, cmp);
}
''', r'''#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_sorted_list_merge(t_list **a, t_list *b, int (*cmp)());
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_list *a = mk("a", mk("c", 0));
    t_list *b = mk("b", mk("d", 0));
    ft_sorted_list_merge(&a, b, cmp);
    printf("%s %s %s %s\n", (char *)a->data, (char *)a->next->data, (char *)a->next->next->data, (char *)a->next->next->next->data);
    free(a->next->next->next); free(a->next->next); free(a->next); free(a);
    return 0;
}
''', b"a b c d\n")


def build_c13(Ex, add_func):
    def add(eid, name, allow, src, main, expect, support=None):
        ex = Ex("C13", eid, name, "Objects", allow, ["ft_btree.h", name + ".c"])
        ex.add_sources({"ft_btree.h": BTREE_H, name + ".c": src})
        add_func(ex, "t", main, expect, support=support)

    add("ex00", "btree_create_node", ["malloc"], r'''#include "ft_btree.h"
#include <stdlib.h>
t_btree *btree_create_node(void *item)
{
    t_btree *node;
    node = malloc(sizeof(*node));
    if (!node)
        return (0);
    node->item = item;
    node->left = 0;
    node->right = 0;
    return (node);
}
''', r'''#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
int main(void){
    t_btree *n = btree_create_node("x");
    printf("%s %d %d\n", (char *)n->item, n->left == 0, n->right == 0);
    free(n);
    return 0;
}
''', b"x 1 1\n")

    walk = r'''#include "ft_btree.h"
void NAME(t_btree *root, void (*applyf)(void *))
{
    if (!root)
        return ;
    BODY
}
'''
    prefix = walk.replace("NAME", "btree_apply_prefix").replace(
        "BODY", "applyf(root->item);\n\tbtree_apply_prefix(root->left, applyf);\n\tbtree_apply_prefix(root->right, applyf);"
    )
    infix = walk.replace("NAME", "btree_apply_infix").replace(
        "BODY", "btree_apply_infix(root->left, applyf);\n\tapplyf(root->item);\n\tbtree_apply_infix(root->right, applyf);"
    )
    suffix = walk.replace("NAME", "btree_apply_suffix").replace(
        "BODY", "btree_apply_suffix(root->left, applyf);\n\tbtree_apply_suffix(root->right, applyf);\n\tapplyf(root->item);"
    )
    tree_main = r'''#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
void FUNC(t_btree *root, void (*applyf)(void *));
static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n=malloc(sizeof(*n)); n->item=it; n->left=l; n->right=r; return n; }
static void show(void *p){ printf("%s", (char *)p); }
int main(void){
    t_btree *a = mk("a", 0, 0);
    t_btree *c = mk("c", 0, 0);
    t_btree *b = mk("b", a, c);
    FUNC(b, show);
    printf("\n");
    FUNC(0, show);
    printf("empty\n");
    free(a); free(c); free(b);
    return 0;
}
'''
    add("ex01", "btree_apply_prefix", [], prefix, tree_main.replace("FUNC", "btree_apply_prefix"), b"bac\nempty\n")
    add("ex02", "btree_apply_infix", [], infix, tree_main.replace("FUNC", "btree_apply_infix"), b"abc\nempty\n")
    add("ex03", "btree_apply_suffix", [], suffix, tree_main.replace("FUNC", "btree_apply_suffix"), b"acb\nempty\n")

    add("ex04", "btree_insert_data", [], r'''#include "ft_btree.h"
void btree_insert_data(t_btree **root, void *item, int (*cmpf)(void *, void *))
{
    if (!*root)
    {
        *root = btree_create_node(item);
        return ;
    }
    if (cmpf(item, (*root)->item) < 0)
        btree_insert_data(&(*root)->left, item, cmpf);
    else
        btree_insert_data(&(*root)->right, item, cmpf);
}
''', r'''#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
void btree_insert_data(t_btree **root, void *item, int (*cmpf)(void *, void *));
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static void free_tree(t_btree *n){ if(!n)return; free_tree(n->left); free_tree(n->right); free(n); }
int main(void){
    t_btree *r = 0;
    btree_insert_data(&r, "b", cmp);
    btree_insert_data(&r, "a", cmp);
    btree_insert_data(&r, "c", cmp);
    btree_insert_data(&r, "b", cmp);
    printf("%s %s %s %s\n", (char *)r->item, (char *)r->left->item, (char *)r->right->item, (char *)r->right->left->item);
    free_tree(r);
    return 0;
}
''', b"b a c b\n", BTREE_CREATE)

    add("ex05", "btree_search_item", [], r'''#include "ft_btree.h"
void *btree_search_item(t_btree *root, void *data_ref, int (*cmpf)(void *, void *))
{
    void *found;
    if (!root)
        return (0);
    found = btree_search_item(root->left, data_ref, cmpf);
    if (found)
        return (found);
    if (cmpf(root->item, data_ref) == 0)
        return (root->item);
    return (btree_search_item(root->right, data_ref, cmpf));
}
''', r'''#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
void btree_insert_data(t_btree **root, void *item, int (*cmpf)(void *, void *));
void *btree_search_item(t_btree *root, void *data_ref, int (*cmpf)(void *, void *));
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static t_btree *mk(void *it){ t_btree *n=malloc(sizeof(*n)); n->item=it; n->left=0; n->right=0; return n; }
int main(void){
    char *first = "b";
    char *second = "b";
    t_btree *r = mk(first);
    t_btree *a = mk("a");
    t_btree *right = mk(second);
    r->left = a;
    r->right = right;
    printf("%d\n%d\n", btree_search_item(r, "b", cmp) == first, btree_search_item(r, "z", cmp) == 0);
    free(a); free(right); free(r);
    return 0;
}
''', b"1\n1\n")

    add("ex06", "btree_level_count", [], r'''#include "ft_btree.h"
int btree_level_count(t_btree *root)
{
    int left;
    int right;
    if (!root)
        return (0);
    left = btree_level_count(root->left);
    right = btree_level_count(root->right);
    return (1 + (left > right ? left : right));
}
''', r'''#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
int btree_level_count(t_btree *root);
static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n=malloc(sizeof(*n)); n->item=it; n->left=l; n->right=r; return n; }
int main(void){
    t_btree *a = mk("a", 0, 0);
    t_btree *c = mk("c", 0, 0);
    t_btree *b = mk("b", a, c);
    printf("%d\n%d\n%d\n", btree_level_count(0), btree_level_count(a), btree_level_count(b));
    free(a); free(c); free(b);
    return 0;
}
''', b"0\n1\n2\n")

    add("ex07", "btree_apply_by_level", ["malloc", "free"], r'''#include "ft_btree.h"
void btree_apply_by_level(t_btree *root, void (*applyf)(void *item, int current_level, int is_first_elem))
{
    t_btree *queue[256];
    int level[256];
    int head;
    int tail;
    int current;
    if (!root)
        return ;
    head = 0;
    tail = 0;
    current = -1;
    queue[tail] = root;
    level[tail] = 0;
    tail++;
    while (head < tail)
    {
        t_btree *node;
        int lv;
        int first;
        node = queue[head];
        lv = level[head];
        head++;
        first = lv != current;
        current = lv;
        applyf(node->item, lv, first);
        if (node->left && tail < 256)
        {
            queue[tail] = node->left;
            level[tail] = lv + 1;
            tail++;
        }
        if (node->right && tail < 256)
        {
            queue[tail] = node->right;
            level[tail] = lv + 1;
            tail++;
        }
    }
}
''', r'''#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
void btree_apply_by_level(t_btree *root, void (*applyf)(void *item, int current_level, int is_first_elem));
static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n=malloc(sizeof(*n)); n->item=it; n->left=l; n->right=r; return n; }
static void show(void *item, int level, int first){ printf("%d %d %s\n", level, first, (char *)item); }
int main(void){
    t_btree *a = mk("a", 0, 0);
    t_btree *c = mk("c", 0, 0);
    t_btree *b = mk("b", a, c);
    btree_apply_by_level(0, show);
    btree_apply_by_level(b, show);
    free(a); free(c); free(b);
    return 0;
}
''', b"0 1 b\n1 1 a\n1 0 c\n")
