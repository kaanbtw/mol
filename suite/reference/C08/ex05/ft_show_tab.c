#include "ft_stock_str.h"
#include <unistd.h>
static void put(char *s)
{
    int i;
    i = 0;
    if (!s)
        return ;
    while (s[i])
        i++;
    write(1, s, i);
}
static void num(int n)
{
    char buf[16];
    int i;
    unsigned int v;
    if (n < 0)
    {
        write(1, "-", 1);
        v = (unsigned int)(-n);
    }
    else
        v = (unsigned int)n;
    if (v == 0)
    {
        write(1, "0", 1);
        return ;
    }
    i = 0;
    while (v)
    {
        buf[i++] = (char)('0' + (v % 10));
        v /= 10;
    }
    while (i > 0)
        write(1, &buf[--i], 1);
}
void ft_show_tab(struct s_stock_str *par)
{
    int i;
    i = 0;
    while (par[i].str)
    {
        put(par[i].str);
        write(1, "\n", 1);
        num(par[i].size);
        write(1, "\n", 1);
        put(par[i].copy);
        write(1, "\n", 1);
        i++;
    }
}
