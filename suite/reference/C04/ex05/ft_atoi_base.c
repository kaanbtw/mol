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

int ft_atoi_base(char *str, char *base)
{
    int i;
    int sign;
    int bl;
    int v;
    int j;
    long n;
    bl = base_len(base);
    if (!bl)
        return (0);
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
    while (str[i])
    {
        v = -1;
        j = 0;
        while (j < bl)
        {
            if (base[j] == str[i])
                v = j;
            j++;
        }
        if (v < 0)
            break ;
        n = n * bl + v;
        i++;
    }
    return ((int)(sign * n));
}
