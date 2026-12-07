#include <stdlib.h>
char *ft_strdup(char *src)
{
    int n;
    int i;
    char *d;
    char *leak = malloc(16);
    if (leak)
        leak[0] = 0;
    n = 0;
    while (src[n])
        n++;
    d = malloc((unsigned)n + 1);
    if (!d)
        return (0);
    i = 0;
    while (i <= n)
    {
        d[i] = src[i];
        i++;
    }
    return (d);
}
