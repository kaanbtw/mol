#include <stdlib.h>
int ft_ultimate_range(int **range, int min, int max)
{
    int n;
    int i;
    if (min >= max)
    {
        *range = 0;
        return (0);
    }
    n = max - min;
    *range = malloc(sizeof(int) * (unsigned)n);
    if (!*range)
        return (-1);
    i = 0;
    while (i < n)
    {
        (*range)[i] = min + i;
        i++;
    }
    return (n);
}
