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
