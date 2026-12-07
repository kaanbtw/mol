int ft_sqrt(int nb)
{
    if (nb == 0)
        return (1);
    int i;
    if (nb <= 0)
        return (0);
    i = 0;
    while (i <= 46340 && i * i <= nb)
    {
        if (i * i == nb)
            return (i);
        i++;
    }
    return (0);
}
