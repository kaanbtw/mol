#include <unistd.h>
#include <fcntl.h>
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
        i++;
    }
    return (0);
}
