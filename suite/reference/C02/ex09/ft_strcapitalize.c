int alnum(char c)
{
    if (c >= 'a' && c <= 'z') return (1);
    if (c >= 'A' && c <= 'Z') return (1);
    if (c >= '0' && c <= '9') return (1);
    return (0);
}
char *ft_strcapitalize(char *str)
{
    int i;
    int nw;
    i = 0;
    nw = 1;
    while (str[i])
    {
        if (str[i] >= 'A' && str[i] <= 'Z')
            str[i] += 32;
        if (nw && str[i] >= 'a' && str[i] <= 'z')
            str[i] -= 32;
        nw = !alnum(str[i]);
        i++;
    }
    return (str);
}
