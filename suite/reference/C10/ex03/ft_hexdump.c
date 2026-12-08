#include <unistd.h>
#include <fcntl.h>
#include <errno.h>
#include <string.h>
#include <libgen.h>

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
#include <unistd.h>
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
            else
                report(argv[0], argv[i]);
            i++;
        }
    }
    dump(buf, len);
    free(buf);
    return (0);
}
