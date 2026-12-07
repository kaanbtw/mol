#include <unistd.h>
static int cmp(char *a, char *b)
{
    int i;
    i = 0;
    while (a[i] && a[i] == b[i])
        i++;
    return ((unsigned char)a[i] - (unsigned char)b[i]);
}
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
    int j;
    char *tmp;
    i = 1;
    while (i < argc)
    {
        j = 1;
        while (j + 1 < argc)
        {
            if (cmp(argv[j], argv[j + 1]) > 0)
            {
                tmp = argv[j];
                argv[j] = argv[j + 1];
                argv[j + 1] = tmp;
            }
            j++;
        }
        i++;
    }
    i = 1;
    while (i < argc)
    {
        line(argv[i]);
        i++;
    }
    return (0);
}
