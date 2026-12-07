#include <stdlib.h>
static int slen(char *s)
{
    int i;
    i = 0;
    while (s[i])
        i++;
    return (i);
}
char *ft_strjoin(int size, char **strs, char *sep)
{
    int i;
    int j;
    int k;
    int total;
    char *d;
    if (size <= 0)
    {
        d = malloc(1);
        if (d)
            d[0] = 0;
        return (d);
    }
    total = 0;
    i = 0;
    while (i < size)
        total += slen(strs[i++]);
    total += slen(sep) * (size - 1);
    d = malloc((unsigned)total + 1);
    if (!d)
        return (0);
    k = 0;
    i = 0;
    while (i < size)
    {
        j = 0;
        while (strs[i][j])
            d[k++] = strs[i][j++];
        if (i + 1 < size)
        {
            j = 0;
            while (sep[j])
                d[k++] = sep[j++];
        }
        i++;
    }
    d[k] = 0;
    return (d);
}
