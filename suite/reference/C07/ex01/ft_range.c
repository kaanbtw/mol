#include <stdlib.h>
int *ft_range(int min, int max)
{
    int n;
    int i;
    int *p;
    if (min >= max)
        return (0);
    n = max - min;
    p = malloc(sizeof(int) * (unsigned)n);
    if (!p)
        return (0);
    i = 0;
    while (i < n)
    {
        p[i] = min + i;
        i++;
    }
    return (p);
}
