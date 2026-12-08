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
        else
            report(argv[0], argv[i + 3]);
        i++;
    }
    return (0);
}
