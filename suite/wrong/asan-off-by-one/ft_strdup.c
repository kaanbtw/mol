#include <stdlib.h>
char *ft_strdup(char *src)
{
    int n;
    int i;
    char *out;
    n = 0;
    while (src[n])
        n++;
    out = malloc((unsigned)n + 1);
    if (!out)
        return (0);
    i = 0;
    while (i <= n)
    {
        out[i] = src[i];
        i++;
    }
    out[n + 1] = 0;
    return (out);
}
