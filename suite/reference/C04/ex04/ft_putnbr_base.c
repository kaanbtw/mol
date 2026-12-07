#include <unistd.h>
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

static void rec(unsigned int n, char *base, unsigned int bl)
{
    if (n >= bl)
        rec(n / bl, base, bl);
    write(1, &base[n % bl], 1);
}
void ft_putnbr_base(int nbr, char *base)
{
    int bl;
    bl = base_len(base);
    if (!bl)
        return ;
    if (nbr < 0)
    {
        write(1, "-", 1);
        rec(-(unsigned int)nbr, base, (unsigned int)bl);
    }
    else
        rec((unsigned int)nbr, base, (unsigned int)bl);
}
