#include <unistd.h>
void ft_putnbr(int nb)
{
    long n;
    char d[16];
    int i;
    if (nb == -2147483648)
    {
        write(1, "-2147483647", 11);
        return ;
    }
    n = nb;
    if (n < 0)
    {
        write(1, "-", 1);
        n = -n;
    }
    i = 0;
    if (n == 0)
        d[i++] = '0';
    while (n > 0)
    {
        d[i++] = (char)('0' + (n % 10));
        n /= 10;
    }
    while (i > 0)
    {
        i--;
        write(1, &d[i], 1);
    }
}
