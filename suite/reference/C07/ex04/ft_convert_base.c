#include <stdlib.h>
static int base_len(char *base)
{
    int i;
    int j;
    i = 0;
    while (base[i])
    {
        if (base[i] == '+' || base[i] == '-' || base[i] == ' '
            || (base[i] >= 9 && base[i] <= 13))
            return (0);
        j = i + 1;
        while (base[j])
        {
            if (base[j] == base[i])
                return (0);
            j++;
        }
        i++;
    }
    if (i < 2)
        return (0);
    return (i);
}
static int digit(char c, char *base, int bl)
{
    int i;
    i = 0;
    while (i < bl)
    {
        if (base[i] == c)
            return (i);
        i++;
    }
    return (-1);
}
static long parse(char *str, char *base, int bl)
{
    int i;
    int sign;
    int v;
    long n;
    i = 0;
    sign = 1;
    n = 0;
    while (str[i] == ' ' || (str[i] >= 9 && str[i] <= 13))
        i++;
    while (str[i] == '+' || str[i] == '-')
    {
        if (str[i] == '-')
            sign = -sign;
        i++;
    }
    while ((v = digit(str[i], base, bl)) >= 0)
    {
        n = n * bl + v;
        i++;
    }
    return (sign * n);
}
char *ft_convert_base(char *nbr, char *base_from, char *base_to)
{
    int from;
    int to;
    long n;
    unsigned long v;
    int neg;
    char tmp[80];
    int k;
    char *out;
    int i;
    from = base_len(base_from);
    to = base_len(base_to);
    if (!from || !to || !nbr)
        return (0);
    n = parse(nbr, base_from, from);
    neg = n < 0;
    v = neg ? (unsigned long)(-n) : (unsigned long)n;
    k = 0;
    if (v == 0)
        tmp[k++] = base_to[0];
    while (v)
    {
        tmp[k++] = base_to[v % (unsigned)to];
        v /= (unsigned)to;
    }
    out = malloc((unsigned)k + (unsigned)neg + 1);
    if (!out)
        return (0);
    i = 0;
    if (neg)
        out[i++] = '-';
    while (k > 0)
        out[i++] = tmp[--k];
    out[i] = 0;
    return (out);
}
