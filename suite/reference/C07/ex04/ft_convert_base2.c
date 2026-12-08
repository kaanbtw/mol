int base_len(char *base)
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
int digit(char c, char *base, int bl)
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
