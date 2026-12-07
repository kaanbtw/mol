#include <stdlib.h>
static int is_sep(char c, char *charset)
{
    int i;
    i = 0;
    while (charset[i])
    {
        if (charset[i] == c)
            return (1);
        i++;
    }
    return (0);
}
char **ft_split(char *str, char *charset)
{
    int i;
    int n;
    int w;
    char **out;
    n = 0;
    i = 0;
    while (str[i])
    {
        while (str[i] && is_sep(str[i], charset))
            i++;
        if (str[i])
        {
            n++;
            while (str[i] && !is_sep(str[i], charset))
                i++;
        }
    }
    out = malloc(sizeof(char *) * (unsigned)(n + 1));
    if (!out)
        return (0);
    i = 0;
    w = 0;
    while (str[i])
    {
        int start;
        int len;
        int k;
        while (str[i] && is_sep(str[i], charset))
            i++;
        if (!str[i])
            break ;
        start = i;
        while (str[i] && !is_sep(str[i], charset))
            i++;
        len = i - start;
        out[w] = malloc((unsigned)len + 1);
        if (!out[w])
            return (0);
        k = 0;
        while (k < len)
        {
            out[w][k] = str[start + k];
            k++;
        }
        out[w][len] = 0;
        w++;
    }
    out[w] = 0;
    return (out);
}
