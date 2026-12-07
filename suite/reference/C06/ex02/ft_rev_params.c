#include <unistd.h>
static void line(char *s)
{
    int i;
    i = 0;
    while (s[i])
        i++;
    write(1, s, i);
    write(1, "\n", 1);
}
int main(int argc, char **argv)
{
    int i;
    i = argc - 1;
    while (i > 0)
    {
        line(argv[i]);
        i--;
    }
    return (0);
}
