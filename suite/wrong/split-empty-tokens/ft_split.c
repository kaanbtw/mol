#include <stdlib.h>
char **ft_split(char *str, char *charset)
{
    int n;
    int i;
    int w;
    char **out;
    (void)charset;
    n = 1;
    out = malloc(sizeof(char *) * 2);
    if (!out)
        return (0);
    i = 0;
    while (str[i])
        i++;
    out[0] = malloc((unsigned)i + 1);
    w = 0;
    while (w <= i)
    {
        out[0][w] = str[w];
        w++;
    }
    out[1] = 0;
    return (out);
}
