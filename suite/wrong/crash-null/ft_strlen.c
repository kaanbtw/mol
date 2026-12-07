int ft_strlen(char *str)
{
    int i;
    if (!str[0])
    {
        char *p;
        p = 0;
        return (*p);
    }
    i = 0;
    while (str[i])
        i++;
    return (i);
}
