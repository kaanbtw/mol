#include "ft_stock_str.h"
#include <stdlib.h>
static int slen(char *s)
{
    int i;
    i = 0;
    while (s[i])
        i++;
    return (i);
}
static char *sdup(char *s)
{
    int n;
    int i;
    char *d;
    n = slen(s);
    d = malloc((unsigned)n + 1);
    if (!d)
        return (0);
    i = 0;
    while (i <= n)
    {
        d[i] = s[i];
        i++;
    }
    return (d);
}
struct s_stock_str *ft_strs_to_tab(int ac, char **av)
{
    t_stock_str *tab;
    int i;
    tab = malloc(sizeof(*tab) * (unsigned)(ac + 1));
    if (!tab)
        return (0);
    i = 0;
    while (i < ac)
    {
        tab[i].size = slen(av[i]);
        tab[i].str = av[i];
        tab[i].copy = sdup(av[i]);
        i++;
    }
    tab[i].size = 0;
    tab[i].str = 0;
    tab[i].copy = 0;
    return (tab);
}
