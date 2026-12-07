unsigned int ft_strlcpy(char *dest, char *src, unsigned int size)
{
    unsigned int i;
    unsigned int n;
    n = 0;
    while (src[n])
        n++;
    if (size == 0)
        return (n);
    i = 0;
    while (src[i] && i + 1 < size)
    {
        dest[i] = src[i];
        i++;
    }
    dest[i] = 0;
    return (n);
}
