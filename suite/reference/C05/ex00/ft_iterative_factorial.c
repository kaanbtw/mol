int ft_iterative_factorial(int nb)
{
    int r;
    int i;
    if (nb < 0)
        return (0);
    r = 1;
    i = 1;
    while (i <= nb)
    {
        r = r * i;
        i++;
    }
    return (r);
}
