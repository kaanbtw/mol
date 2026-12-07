#include <unistd.h>
void print_one(int *d, int n, int *first)
{
    char buf[12];
    int i;
    if (!*first)
        write(1, ", ", 2);
    *first = 0;
    i = 0;
    while (i < n)
    {
        buf[i] = '0' + d[i];
        i++;
    }
    write(1, buf, n);
}
void rec(int *d, int n, int k, int start, int *first)
{
    int i;
    if (k == n)
    {
        print_one(d, n, first);
        return;
    }
    i = start;
    while (i <= 10 - (n - k))
    {
        d[k] = i;
        rec(d, n, k + 1, i + 1, first);
        i++;
    }
}
void ft_print_combn(int n)
{
    int d[10];
    int first;
    first = 1;
    if (n < 1 || n > 9)
        return;
    rec(d, n, 0, 0, &first);
    write(1, "\n", 1);
}
