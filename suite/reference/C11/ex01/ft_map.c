#include <stdlib.h>
int *ft_map(int *tab, int length, int (*f)(int))
{
    int *out;
    int i;
    out = malloc(sizeof(int) * (unsigned)length);
    if (!out)
        return (0);
    i = 0;
    while (i < length)
    {
        out[i] = f(tab[i]);
        i++;
    }
    return (out);
}
