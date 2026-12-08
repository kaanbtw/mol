#include <unistd.h>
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
