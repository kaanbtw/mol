#include <stdio.h>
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
