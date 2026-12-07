"""Exercises C02 ex12 through C13, catalog emission, and wrong solutions."""
from __future__ import annotations

import itertools
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def memory_exercise(Ex, add_func):
    src = r'''#include <unistd.h>
static void put_hex(unsigned long long v, int width)
{
    char buf[16];
    char *h;
    int i;
    h = "0123456789abcdef";
    i = width;
    while (i > 0)
    {
        i--;
        buf[i] = h[v & 15];
        v >>= 4;
    }
    write(1, buf, width);
}
static void line(unsigned char *p, unsigned int off, unsigned int size)
{
    unsigned int i;
    unsigned char c;
    put_hex((unsigned long long)(unsigned long)(p + off), 16);
    write(1, ": ", 2);
    i = 0;
    while (i < 16)
    {
        if (off + i < size)
            put_hex(p[off + i], 2);
        else
            write(1, "  ", 2);
        if (i % 2 == 1)
            write(1, " ", 1);
        i++;
    }
    i = 0;
    while (i < 16 && off + i < size)
    {
        c = p[off + i];
        if (c >= 32 && c <= 126)
            write(1, &c, 1);
        else
            write(1, ".", 1);
        i++;
    }
    write(1, "\n", 1);
}
void *ft_print_memory(void *addr, unsigned int size)
{
    unsigned int off;
    off = 0;
    while (off < size)
    {
        line((unsigned char *)addr, off, size);
        off += 16;
    }
    return (addr);
}
'''
    ex = Ex("C02", "ex12", "ft_print_memory", "Objects", ["write"], ["ft_print_memory.c"])
    ex.add_sources({"ft_print_memory.c": src})
    checker = r'''#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
void *ft_print_memory(void *addr, unsigned int size);
static void append_hex(char **d, unsigned long long v, int width)
{
    char buf[16];
    char *h = "0123456789abcdef";
    int i = width;
    while (i > 0)
    {
        i--;
        buf[i] = h[v & 15];
        v >>= 4;
    }
    memcpy(*d, buf, width);
    *d += width;
}
static char *oracle(unsigned char *p, unsigned int size)
{
    char *buf = malloc((size / 16 + 1) * 80 + 8);
    char *w = buf;
    unsigned int off = 0;
    if (!buf)
        return 0;
    while (off < size)
    {
        unsigned int i = 0;
        append_hex(&w, (unsigned long long)(unsigned long)(p + off), 16);
        *w++ = ':';
        *w++ = ' ';
        while (i < 16)
        {
            if (off + i < size)
                append_hex(&w, p[off + i], 2);
            else
            {
                *w++ = ' ';
                *w++ = ' ';
            }
            if (i % 2 == 1)
                *w++ = ' ';
            i++;
        }
        i = 0;
        while (i < 16 && off + i < size)
        {
            unsigned char c = p[off + i];
            *w++ = (c >= 32 && c <= 126) ? c : '.';
            i++;
        }
        *w++ = '\n';
        off += 16;
    }
    *w = 0;
    return buf;
}
static int check(unsigned char *p, unsigned int n)
{
    FILE *f = tmpfile();
    int saved;
    int fd;
    void *ret;
    off_t sz;
    char *got;
    char *exp;
    int ok;
    if (!f)
        return 0;
    fd = fileno(f);
    saved = dup(1);
    dup2(fd, 1);
    ret = ft_print_memory(p, n);
    dup2(saved, 1);
    close(saved);
    sz = lseek(fd, 0, SEEK_END);
    lseek(fd, 0, SEEK_SET);
    got = calloc(1, (size_t)sz + 1);
    if (sz > 0)
        fread(got, 1, (size_t)sz, f);
    fclose(f);
    exp = oracle(p, n);
    ok = ret == (void *)p && exp && (off_t)strlen(exp) == sz && memcmp(got, exp, (size_t)sz) == 0;
    if (!ok)
        fprintf(stderr, "EXP[%s] GOT[%s]\n", exp ? exp : "?", got);
    free(got);
    free(exp);
    return ok;
}
int main(void)
{
    unsigned char empty[1];
    unsigned char a[] = {'A', 10, 127, 31, 0x80, 'Z'};
    unsigned char b[17];
    int i = 0;
    while (i < 17)
    {
        b[i] = (unsigned char)('a' + (i % 26));
        i++;
    }
    if (!check(empty, 0) || !check(a, 6) || !check(b, 17))
    {
        printf("KO\n");
        return 0;
    }
    printf("OK\n");
    return 0;
}
'''
    add_func(ex, "dump", checker, b"OK\n")


def build_from_c03(Ex, add_func, add_prog, add_lib, H):
    build_c03(Ex, add_func)
    from build_suite_late import build_rest_late
    build_rest_late(Ex, add_func, add_prog, add_lib, H)


def emit(exercises, root):
    from build_suite_late import emit as emit_impl
    emit_impl(exercises, root)


def wrongs(ref, wrong):
    from build_suite_late import wrongs as wrongs_impl
    wrongs_impl(ref, wrong)


def build_c03(Ex, add_func):
    ex = Ex("C03", "ex00", "ft_strcmp", "Objects", [], ["ft_strcmp.c"])
    ex.add_sources({"ft_strcmp.c": '''int ft_strcmp(char *s1, char *s2)
{
    int i;
    i = 0;
    while (s1[i] && s1[i] == s2[i])
        i++;
    return ((unsigned char)s1[i] - (unsigned char)s2[i]);
}
'''})
    add_func(ex, "cmp", r'''#include <stdio.h>
int ft_strcmp(char *a, char *b);
static int sgn(int n){return n<0?-1:n>0?1:0;}
int main(void){
    printf("%d\n", sgn(ft_strcmp("abc","abc")));
    printf("%d\n", sgn(ft_strcmp("abc","abd")));
    printf("%d\n", sgn(ft_strcmp("abd","abc")));
    printf("%d\n", sgn(ft_strcmp("","a")));
    printf("%d\n", sgn(ft_strcmp("","")));
    return 0;
}
''', b"0\n-1\n1\n-1\n0\n")

    ex = Ex("C03", "ex01", "ft_strncmp", "Objects", [], ["ft_strncmp.c"])
    ex.add_sources({"ft_strncmp.c": '''int ft_strncmp(char *s1, char *s2, unsigned int n)
{
    unsigned int i;
    i = 0;
    if (n == 0)
        return (0);
    while (i + 1 < n && s1[i] && s1[i] == s2[i])
        i++;
    return ((unsigned char)s1[i] - (unsigned char)s2[i]);
}
'''})
    add_func(ex, "ncmp", r'''#include <stdio.h>
int ft_strncmp(char *a, char *b, unsigned int n);
static int sgn(int n){return n<0?-1:n>0?1:0;}
int main(void){
    printf("%d\n", sgn(ft_strncmp("abc","abd",2)));
    printf("%d\n", sgn(ft_strncmp("abc","abd",3)));
    printf("%d\n", sgn(ft_strncmp("abc","xyz",0)));
    printf("%d\n", sgn(ft_strncmp("ab","abc",3)));
    return 0;
}
''', b"0\n-1\n0\n-1\n")

    ex = Ex("C03", "ex02", "ft_strcat", "Objects", [], ["ft_strcat.c"])
    ex.add_sources({"ft_strcat.c": '''char *ft_strcat(char *dest, char *src)
{
    int i;
    int j;
    i = 0;
    while (dest[i])
        i++;
    j = 0;
    while (src[j])
        dest[i++] = src[j++];
    dest[i] = 0;
    return (dest);
}
'''})
    add_func(ex, "cat", r'''#include <stdio.h>
char *ft_strcat(char *d, char *s);
int main(void){char d[16]="ab"; char *r=ft_strcat(d,"cd"); printf("%s %d\n", d, r==d); ft_strcat(d,""); printf("%s\n", d); return 0;}
''', b"abcd 1\nabcd\n")

    ex = Ex("C03", "ex03", "ft_strncat", "Objects", [], ["ft_strncat.c"])
    ex.add_sources({"ft_strncat.c": '''char *ft_strncat(char *dest, char *src, unsigned int nb)
{
    unsigned int i;
    unsigned int j;
    i = 0;
    while (dest[i])
        i++;
    j = 0;
    while (j < nb && src[j])
    {
        dest[i + j] = src[j];
        j++;
    }
    dest[i + j] = 0;
    return (dest);
}
'''})
    add_func(ex, "ncat", r'''#include <stdio.h>
char *ft_strncat(char *d, char *s, unsigned int n);
int main(void){char d[16]="ab"; ft_strncat(d,"cdef",2); printf("%s\n", d); ft_strncat(d,"Z",0); printf("%s\n", d); return 0;}
''', b"abcd\nabcd\n")

    ex = Ex("C03", "ex04", "ft_strstr", "Objects", [], ["ft_strstr.c"])
    ex.add_sources({"ft_strstr.c": '''char *ft_strstr(char *str, char *to_find)
{
    int i;
    int j;
    if (!to_find[0])
        return (str);
    i = 0;
    while (str[i])
    {
        j = 0;
        while (to_find[j] && str[i + j] == to_find[j])
            j++;
        if (!to_find[j])
            return (str + i);
        i++;
    }
    return (0);
}
'''})
    add_func(ex, "str", r'''#include <stdio.h>
char *ft_strstr(char *s, char *f);
int main(void){
    char *s = "abcabc";
    char *r = ft_strstr(s, "cab");
    printf("%s\n", r);
    printf("%d\n", ft_strstr(s, "") == s);
    printf("%s\n", ft_strstr(s, "zz") ? "bad" : "NULL");
    printf("%s\n", ft_strstr(s, "abcabc"));
    return 0;
}
''', b"cabc\n1\nNULL\nabcabc\n")

    ex = Ex("C03", "ex05", "ft_strlcat", "Objects", [], ["ft_strlcat.c"])
    ex.add_sources({"ft_strlcat.c": '''unsigned int ft_strlcat(char *dest, char *src, unsigned int size)
{
    unsigned int d;
    unsigned int s;
    unsigned int i;
    d = 0;
    while (d < size && dest[d])
        d++;
    s = 0;
    while (src[s])
        s++;
    if (d == size)
        return (size + s);
    i = 0;
    while (src[i] && d + i + 1 < size)
    {
        dest[d + i] = src[i];
        i++;
    }
    dest[d + i] = 0;
    return (d + s);
}
'''})
    add_func(ex, "lcat", r'''#include <stdio.h>
unsigned int ft_strlcat(char *d, char *s, unsigned int n);
int main(void){
    char a[16] = "hello";
    char b[8] = "hello";
    char c[8] = "hi";
    printf("%u [%s]\n", ft_strlcat(a, "!", 10), a);
    printf("%u [%s]\n", ft_strlcat(b, "XY", 5), b);
    printf("%u [%s]\n", ft_strlcat(c, "world", 4), c);
    return 0;
}
''', b"6 [hello!]\n7 [hello]\n7 [hiw]\n")
